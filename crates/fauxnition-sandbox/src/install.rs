use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

use fauxnition_core::error::{Error, Result};
use fauxnition_live::realm::{HostSpec, Realm, Shape};

use crate::profile::Profile;

#[derive(Debug, Clone, Default)]
pub struct Misses {
    entries: Arc<Mutex<Vec<String>>>,
}

impl Misses {
    pub fn record(&self, what: &str) {
        if let Ok(mut entries) = self.entries.lock()
            && entries.len() < 4096
            && !entries.iter().any(|entry| entry == what)
        {
            entries.push(what.to_string());
        }
    }

    pub fn all(&self) -> Vec<String> {
        self.entries.lock().map(|entries| entries.clone()).unwrap_or_default()
    }

    pub fn is_empty(&self) -> bool {
        self.all().is_empty()
    }
}

const SCAFFOLD: &str = r#"
globalThis.__fauxnitionDefine = function (holder, name, getter) {
  Object.defineProperty(holder, name, {
    get: getter,
    set: undefined,
    enumerable: true,
    configurable: true
  });
};

globalThis.__fauxnitionTag = function (Ctor, name) {
  Object.defineProperty(Ctor, "name", { value: name, configurable: true });
  Object.defineProperty(Ctor.prototype, "constructor", {
    value: Ctor,
    writable: true,
    configurable: true
  });
  Object.defineProperty(Ctor.prototype, Symbol.toStringTag, {
    value: name,
    configurable: true
  });
  globalThis[name] = Ctor;
  return Ctor;
};

globalThis.__fauxnitionInterface = function (constructorName, parentName) {
  var Ctor = function () {
    throw new TypeError("Illegal constructor");
  };

  Object.defineProperty(Ctor, "name", { value: constructorName, configurable: true });

  if (parentName && globalThis[parentName]) {
    Object.setPrototypeOf(Ctor.prototype, globalThis[parentName].prototype);
    Object.setPrototypeOf(Ctor, globalThis[parentName]);
  }

  Object.defineProperty(Ctor.prototype, "constructor", {
    value: Ctor,
    writable: true,
    configurable: true
  });

  Object.defineProperty(Ctor.prototype, Symbol.toStringTag, {
    value: constructorName,
    configurable: true
  });

  globalThis[constructorName] = Ctor;
  return Ctor;
};

globalThis.__fauxnitionInstance = function (constructorName, instanceName) {
  var Ctor = globalThis[constructorName];

  if (instanceName === "globalThis") {
    Object.setPrototypeOf(globalThis, Ctor.prototype);
    return globalThis;
  }

  var instance = Object.create(Ctor.prototype);
  Object.defineProperty(globalThis, instanceName, {
    value: instance,
    writable: false,
    enumerable: true,
    configurable: true
  });
  return instance;
};
"#;

const EVENT_TARGET: &str = r#"
(function () {
  var EventTarget = function () {};
  Object.defineProperty(EventTarget, "name", { value: "EventTarget", configurable: true });
  Object.defineProperty(EventTarget.prototype, Symbol.toStringTag, {
    value: "EventTarget",
    configurable: true
  });
  globalThis.EventTarget = EventTarget;
})();
"#;

const EVENT_TARGET_METHODS: &str = r#"
(function () {
  EventTarget.prototype.addEventListener = __fauxnitionAddListener;
  EventTarget.prototype.removeEventListener = __fauxnitionRemoveListener;
  EventTarget.prototype.dispatchEvent = __fauxnitionDispatchEvent;

  delete globalThis.__fauxnitionAddListener;
  delete globalThis.__fauxnitionRemoveListener;
  delete globalThis.__fauxnitionDispatchEvent;
})();
"#;

pub struct Sandbox {
    misses: Misses,
    installed: Vec<String>,
}

impl Sandbox {
    pub fn misses(&self) -> Vec<String> {
        self.misses.all()
    }

    pub fn misses_handle(&self) -> Misses {
        self.misses.clone()
    }

    pub fn installed(&self) -> &[String] {
        &self.installed
    }
}

pub fn install(realm: &mut Realm, profile: &Profile) -> Result<Sandbox> {
    profile.validate()?;

    let misses = Misses::default();
    let mut installed = Vec::new();

    realm.eval_unit(EVENT_TARGET, "fauxnition:event-target")?;
    realm.eval_unit(SCAFFOLD, "fauxnition:scaffold")?;

    native_noop(realm, "__fauxnitionAddListener", "addEventListener", Value::Null)?;
    native_noop(realm, "__fauxnitionRemoveListener", "removeEventListener", Value::Null)?;
    native_noop(realm, "__fauxnitionDispatchEvent", "dispatchEvent", json!(true))?;
    realm.eval_unit(EVENT_TARGET_METHODS, "fauxnition:event-target-methods")?;

    for interface in &profile.interfaces {
        let parent = if interface.constructor == "Window" { "EventTarget" } else { "" };

        realm.eval_unit(
            &format!(
                "__fauxnitionInterface({}, {});",
                json!(interface.constructor),
                json!(parent)
            ),
            "fauxnition:interface",
        )?;

        realm.brand_object(&format!("{}.prototype", interface.constructor), &interface.brand)?;

        realm.eval_unit(
            &format!(
                "__fauxnitionInstance({}, {});",
                json!(interface.constructor),
                json!(interface.instance)
            ),
            "fauxnition:instance",
        )?;

        for (name, value) in &interface.properties {
            let host = format!("__fauxnition${}${}", interface.brand, name);
            let answer = value.clone();

            let display = format!("get {name}");

            realm.register(
                HostSpec::new(&host).called(&display).on_brand(&interface.brand),
                Box::new(move |_args| Ok(answer.clone())),
            )?;

            realm.eval_unit(
                &format!(
                    "__fauxnitionDefine({}.prototype, {}, {host}); delete globalThis[{}];",
                    interface.constructor,
                    json!(name),
                    json!(host)
                ),
                "fauxnition:accessor",
            )?;

            installed.push(format!("{}.{name}", interface.constructor));
        }
    }

    install_plugins(realm, profile)?;
    install_webgl(realm, profile, &misses)?;
    install_media(realm, profile, &misses)?;
    install_queries(realm, profile, &misses)?;

    realm.eval_unit(
        "delete globalThis.__fauxnitionDefine; delete globalThis.__fauxnitionInterface; \
         delete globalThis.__fauxnitionInstance; delete globalThis.__fauxnitionTag;",
        "fauxnition:cleanup",
    )?;

    Ok(Sandbox { misses, installed })
}

fn install_plugins(realm: &mut Realm, profile: &Profile) -> Result<()> {
    if profile.plugins.is_empty() {
        return Ok(());
    }

    let entries = serde_json::to_string(&profile.plugins)
        .map_err(|error| Error::msg(format!("plugins did not serialise: {error}")))?;

    realm.eval_unit(
        &format!(
            r#"
(function () {{
  var described = {entries};

  var Plugin = __fauxnitionTag(function () {{ throw new TypeError("Illegal constructor"); }}, "Plugin");
  var PluginArray = __fauxnitionTag(
    function () {{ throw new TypeError("Illegal constructor"); }},
    "PluginArray"
  );

  var list = Object.create(PluginArray.prototype);

  // A named alias is what `navigator.plugins["PDF Viewer"]` reads. Two plugins can carry the same
  // name, and a privacy browser that invents plugins gives its inventions an empty mime type, so
  // the first alias wins rather than the second throwing and taking the whole surface with it.
  var alias = function (owner, name, value) {{
    if (!name || Object.prototype.hasOwnProperty.call(owner, name)) return;
    Object.defineProperty(owner, name, {{ value: value, enumerable: false }});
  }};

  var MimeType = __fauxnitionTag(function () {{ throw new TypeError("Illegal constructor"); }}, "MimeType");

  described.forEach(function (entry, index) {{
    var plugin = Object.create(Plugin.prototype);
    Object.defineProperty(plugin, "name", {{ value: entry.name, enumerable: true }});
    Object.defineProperty(plugin, "filename", {{ value: entry.filename, enumerable: true }});
    Object.defineProperty(plugin, "description", {{ value: entry.description, enumerable: true }});

    var types = entry.mime_types || [];

    types.forEach(function (name, at) {{
      var type = Object.create(MimeType.prototype);
      Object.defineProperty(type, "type", {{ value: name, enumerable: true }});
      Object.defineProperty(type, "suffixes", {{ value: "pdf", enumerable: true }});
      Object.defineProperty(type, "description", {{ value: entry.description, enumerable: true }});
      Object.defineProperty(type, "enabledPlugin", {{ value: plugin, enumerable: true }});
      Object.defineProperty(plugin, String(at), {{ value: type, enumerable: true }});
      alias(plugin, name, type);
    }});

    Object.defineProperty(plugin, "length", {{ value: types.length, enumerable: true }});
    Plugin.prototype.item = function (at) {{ return this[at >>> 0] || null; }};
    Plugin.prototype.namedItem = function (name) {{ return this[name] || null; }};

    Object.defineProperty(list, String(index), {{ value: plugin, enumerable: true }});
    alias(list, entry.name, plugin);
  }});

  Object.defineProperty(list, "length", {{ value: described.length, enumerable: true }});
  PluginArray.prototype.item = function item(index) {{ return this[index >>> 0] || null; }};
  PluginArray.prototype.namedItem = function namedItem(name) {{ return this[name] || null; }};
  PluginArray.prototype.refresh = function refresh() {{}};

  var read = function () {{ return list; }};
  Object.defineProperty(read, "name", {{ value: "get plugins", configurable: true }});

  Object.defineProperty(Navigator.prototype, "plugins", {{
    get: read,
    enumerable: true,
    configurable: true
  }});
}})();
"#
        ),
        "fauxnition:plugins",
    )
}

fn install_webgl(realm: &mut Realm, profile: &Profile, misses: &Misses) -> Result<()> {
    install_webgl_context(
        realm,
        misses,
        "WebGLRenderingContext",
        "__fauxnitionWebglParameter",
        "__fauxnitionWebglExtensions",
        profile.webgl_parameters.clone(),
        profile.webgl_extensions.clone(),
    )?;

    let parameters = if profile.webgl2_parameters.is_empty() {
        profile.webgl_parameters.clone()
    } else {
        profile.webgl2_parameters.clone()
    };

    let extensions = if profile.webgl2_extensions.is_empty() {
        profile.webgl_extensions.clone()
    } else {
        profile.webgl2_extensions.clone()
    };

    install_webgl_context(
        realm,
        misses,
        "WebGL2RenderingContext",
        "__fauxnitionWebgl2Parameter",
        "__fauxnitionWebgl2Extensions",
        parameters,
        extensions,
    )
}

fn install_webgl_context(
    realm: &mut Realm,
    misses: &Misses,
    constructor: &str,
    parameter_host: &str,
    extension_host: &str,
    parameters: BTreeMap<String, Value>,
    extensions: Vec<String>,
) -> Result<()> {
    let watcher = misses.clone();
    let label = constructor.to_string();

    realm.register_host(
        parameter_host,
        Box::new(move |args| {
            let key = args
                .first()
                .map(render_key)
                .unwrap_or_else(|| "undefined".to_string());

            match parameters.get(&key) {
                Some(value) => Ok(value.clone()),
                None => {
                    watcher.record(&format!("{label} getParameter({key})"));
                    Ok(Value::Null)
                }
            }
        }),
    )?;

    realm.register_host(
        extension_host,
        Box::new(move |_args| Ok(json!(extensions))),
    )?;

    realm.eval_unit(
        &format!(
            r#"
(function () {{
  var Ctx = __fauxnitionTag(
    function () {{ throw new TypeError("Illegal constructor"); }},
    "{constructor}"
  );

  Ctx.prototype.getParameter = {parameter_host};
  Ctx.prototype.getSupportedExtensions = {extension_host};
  Ctx.prototype.getExtension = function (name) {{
    var supported = this.getSupportedExtensions() || [];
    if (supported.indexOf(name) < 0) return null;
    if (name === "WEBGL_debug_renderer_info") {{
      return {{ UNMASKED_VENDOR_WEBGL: 37445, UNMASKED_RENDERER_WEBGL: 37446 }};
    }}
    return {{}};
  }};

  delete globalThis.{parameter_host};
  delete globalThis.{extension_host};
}})();
"#
        ),
        "fauxnition:webgl",
    )
}

fn install_media(realm: &mut Realm, profile: &Profile, misses: &Misses) -> Result<()> {
    let watcher = misses.clone();

    realm.register_host(
        "__fauxnitionCanPlayTypeMiss",
        Box::new(move |args| {
            let key = args
                .first()
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            watcher.record(&format!("canPlayType({key})"));
            Ok(Value::Null)
        }),
    )?;

    let support = json!(profile.media_support).to_string();

    realm.eval_unit(
        &format!(
            r#"
(function () {{
  var support = {support};
  var miss = globalThis.__fauxnitionCanPlayTypeMiss;

  var Media = __fauxnitionTag(
    function () {{ throw new TypeError("Illegal constructor"); }},
    "HTMLMediaElement"
  );

  Media.prototype.canPlayType = function canPlayType(type) {{
    var key = String(type);
    if (Object.prototype.hasOwnProperty.call(support, key)) return support[key];
    miss(key);
    return "";
  }};

  delete globalThis.__fauxnitionCanPlayTypeMiss;
}})();
"#
        ),
        "fauxnition:media",
    )
}

fn state_accessor(
    realm: &mut Realm,
    slot: &str,
    brand: &str,
    field: &'static str,
) -> Result<()> {
    realm.register(
        HostSpec::new(slot)
            .called(&format!("get {field}"))
            .on_brand(brand)
            .with_state(),
        Box::new(move |args| {
            Ok(args
                .first()
                .and_then(|state| state.get(field))
                .cloned()
                .unwrap_or(Value::Null))
        }),
    )
}

fn native_noop(realm: &mut Realm, slot: &str, display: &str, answer: Value) -> Result<()> {
    realm.register(
        HostSpec::new(slot).called(display).taking(1),
        Box::new(move |_args| Ok(answer.clone())),
    )
}

fn install_queries(realm: &mut Realm, profile: &Profile, misses: &Misses) -> Result<()> {
    realm.eval_unit(
        r#"
__fauxnitionInterface("MediaQueryList", "EventTarget");
__fauxnitionInterface("PermissionStatus", "EventTarget");
__fauxnitionInterface("Permissions", "");
"#,
        "fauxnition:query-interfaces",
    )?;

    realm.brand_object("MediaQueryList.prototype", "MediaQueryList")?;
    realm.brand_object("PermissionStatus.prototype", "PermissionStatus")?;
    realm.brand_object("Permissions.prototype", "Permissions")?;

    let queries: BTreeMap<String, bool> = profile
        .media_queries
        .iter()
        .map(|(query, answer)| (tighten(query), *answer))
        .collect();
    let watcher = misses.clone();

    realm.register(
        HostSpec::new("__fauxnitionMatchMedia")
            .called("matchMedia")
            .taking(1)
            .building(Shape::new("MediaQueryList.prototype").branded("MediaQueryList")),
        Box::new(move |args| {
            let key = args
                .first()
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();

            let matches = match queries.get(&tighten(&key)) {
                Some(answer) => *answer,
                None => {
                    watcher.record(&format!("matchMedia({key})"));
                    false
                }
            };

            Ok(json!({ "media": key, "matches": matches }))
        }),
    )?;

    state_accessor(realm, "__fauxnitionMqlMedia", "MediaQueryList", "media")?;
    state_accessor(realm, "__fauxnitionMqlMatches", "MediaQueryList", "matches")?;
    native_noop(realm, "__fauxnitionMqlAdd", "addListener", Value::Null)?;
    native_noop(realm, "__fauxnitionMqlRemove", "removeListener", Value::Null)?;

    let permissions = profile.permissions.clone();
    let watcher = misses.clone();

    realm.register(
        HostSpec::new("__fauxnitionPermissionQuery")
            .called("query")
            .taking(1)
            .on_brand("Permissions")
            .building(
                Shape::new("PermissionStatus.prototype")
                    .branded("PermissionStatus")
                    .in_a_promise(),
            ),
        Box::new(move |args| {
            let key = args
                .first()
                .and_then(|spec| spec.get("name"))
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();

            match permissions.get(&key) {
                Some(state) if state.starts_with("error:") => {
                    Err(Error::msg(state.trim_start_matches("error:").to_string()))
                }
                Some(state) if state == "invalid" => Err(Error::msg(format!(
                    "Failed to execute 'query' on 'Permissions': Failed to read the 'name' \
                     property from 'PermissionDescriptor': The provided value '{key}' is not a \
                     valid enum value of type PermissionName."
                ))),
                Some(state) => Ok(json!({ "name": key, "state": state })),
                None => {
                    watcher.record(&format!("permissions.query({key})"));
                    Err(Error::msg(format!(
                        "Failed to execute 'query' on 'Permissions': Failed to read the 'name' \
                         property from 'PermissionDescriptor': The provided value '{key}' is not a \
                         valid enum value of type PermissionName."
                    )))
                }
            }
        }),
    )?;

    state_accessor(realm, "__fauxnitionPermissionName", "PermissionStatus", "name")?;
    state_accessor(realm, "__fauxnitionPermissionState", "PermissionStatus", "state")?;

    realm.register(
        HostSpec::new("__fauxnitionNavigatorPermissions")
            .called("get permissions")
            .on_brand("Navigator")
            .building(Shape::new("Permissions.prototype").shared()),
        Box::new(|_args| Ok(json!({}))),
    )?;

    realm.eval_unit(
        r#"
(function () {
  __fauxnitionDefine(MediaQueryList.prototype, "media", __fauxnitionMqlMedia);
  __fauxnitionDefine(MediaQueryList.prototype, "matches", __fauxnitionMqlMatches);
  MediaQueryList.prototype.addListener = __fauxnitionMqlAdd;
  MediaQueryList.prototype.removeListener = __fauxnitionMqlRemove;

  Permissions.prototype.query = __fauxnitionPermissionQuery;
  __fauxnitionDefine(PermissionStatus.prototype, "name", __fauxnitionPermissionName);
  __fauxnitionDefine(PermissionStatus.prototype, "state", __fauxnitionPermissionState);
  __fauxnitionDefine(Navigator.prototype, "permissions", __fauxnitionNavigatorPermissions);

  globalThis.matchMedia = __fauxnitionMatchMedia;

  [
    "__fauxnitionMatchMedia", "__fauxnitionMqlMedia", "__fauxnitionMqlMatches", "__fauxnitionMqlAdd", "__fauxnitionMqlRemove",
    "__fauxnitionPermissionQuery", "__fauxnitionPermissionName", "__fauxnitionPermissionState",
    "__fauxnitionNavigatorPermissions"
  ].forEach(function (slot) { delete globalThis[slot]; });
})();
"#,
        "fauxnition:queries",
    )
}

fn tighten(query: &str) -> String {
    query.chars().filter(|character| !character.is_whitespace()).collect()
}

fn render_key(value: &Value) -> String {
    match value {
        Value::Number(number) => number.to_string(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

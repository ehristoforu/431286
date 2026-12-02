//! JNI bridge for the Android app.
//!
//! Every method returns a JSON document (`{"ok":true,...}` or
//! `{"ok":false,"code":"E_...","error":"..."}`) so the Kotlin side can render
//! structured errors without parsing free-form text.
//!
//! The bridge is intentionally thin: registration, validation and pure protocol
//! helpers only. Platform services (VpnService, TUN, SSH) stay in Kotlin.

use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;
use netless_core::transport::Registry;
use netless_core::{RunningTransport, StartOptions, TransportConfig};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

fn registry() -> Registry {
    let mut registry = Registry::new();
    let _ = registry.register(Arc::new(netless_dpi::DpiTransport::new()));
    let _ = registry.register(Arc::new(netless_tg::TgTransport));
    let _ = registry.register(Arc::new(netless_dns::DnsTransport));
    let _ = registry.register(Arc::new(netless_clash::ClashTransport));
    for profile in netless_lte::profiles() {
        let _ = registry.register(Arc::new(netless_lte::LteTransport::new(profile)));
    }
    registry
}

fn running() -> &'static Mutex<HashMap<String, Arc<dyn RunningTransport>>> {
    static RUNNING: OnceLock<Mutex<HashMap<String, Arc<dyn RunningTransport>>>> = OnceLock::new();
    RUNNING.get_or_init(|| Mutex::new(HashMap::new()))
}

fn next_token() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    format!("run-{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

fn config_from_json(input: &str) -> Result<TransportConfig, String> {
    let value: Value = serde_json::from_str(input).map_err(|e| format!("config JSON: {e}"))?;
    let object = value.as_object().ok_or("config must be a JSON object")?;
    Ok(TransportConfig::from_iter(
        object.iter().map(|(k, v)| (k.clone(), v.clone())),
    ))
}

fn validate_json(transport_id: &str, config_json: &str) -> String {
    let result = (|| {
        let registry = registry();
        let transport = registry.get(transport_id)?;
        let config = config_from_json(config_json).map_err(netless_core::Error::Protocol)?;
        transport.validate(&config)?;
        Ok::<_, netless_core::Error>(json!({
            "ok": true,
            "transport": transport_id,
            "info": transport.info(),
        }))
    })();
    match result {
        Ok(value) => value.to_string(),
        Err(error) => json!({
            "ok": false,
            "code": error.code(),
            "error": error.to_string(),
        })
        .to_string(),
    }
}

fn clash_validate(text: &str) -> String {
    match netless_clash::load(text) {
        Ok(config) => json!({
            "ok": true,
            "summary": netless_clash::summary(&config),
        })
        .to_string(),
        Err(error) => json!({
            "ok": false,
            "code": error.code(),
            "error": error.to_string(),
        })
        .to_string(),
    }
}

fn dns_providers() -> String {
    json!({ "ok": true, "providers": netless_dns::providers() }).to_string()
}

fn dpi_presets() -> String {
    json!({ "ok": true, "presets": netless_dpi::presets() }).to_string()
}

fn lte_profiles() -> String {
    json!({ "ok": true, "profiles": netless_lte::profiles() }).to_string()
}

fn help(env: &mut JNIEnv, text: String) -> jstring {
    match env.new_string(text) {
        Ok(value) => value.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

fn read(env: &mut JNIEnv, value: JString) -> Option<String> {
    env.get_string(&value).ok().map(Into::into)
}

#[no_mangle]
pub extern "system" fn Java_io_netless_app_engine_NativeEngine_nativeVersion(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    help(
        &mut env,
        json!({
            "ok": true,
            "engine": netless_core::ENGINE_VERSION,
            "abi": netless_core::ENGINE_ABI,
            "notice": netless_core::RESEARCH_NOTICE,
        })
        .to_string(),
    )
}

#[no_mangle]
pub extern "system" fn Java_io_netless_app_engine_NativeEngine_nativeTransports(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let registry = registry();
    help(
        &mut env,
        json!({ "ok": true, "transports": registry.list() }).to_string(),
    )
}

#[no_mangle]
pub extern "system" fn Java_io_netless_app_engine_NativeEngine_nativeValidate(
    mut env: JNIEnv,
    _class: JClass,
    transport_id: JString,
    config_json: JString,
) -> jstring {
    let id = read(&mut env, transport_id).unwrap_or_default();
    let config = read(&mut env, config_json).unwrap_or_else(|| "{}".into());
    help(&mut env, validate_json(&id, &config))
}

#[no_mangle]
pub extern "system" fn Java_io_netless_app_engine_NativeEngine_nativeDpiPresets(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    help(&mut env, dpi_presets())
}

#[no_mangle]
pub extern "system" fn Java_io_netless_app_engine_NativeEngine_nativeDnsProviders(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    help(&mut env, dns_providers())
}

#[no_mangle]
pub extern "system" fn Java_io_netless_app_engine_NativeEngine_nativeLteProfiles(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    help(&mut env, lte_profiles())
}

#[no_mangle]
pub extern "system" fn Java_io_netless_app_engine_NativeEngine_nativeClashValidate(
    mut env: JNIEnv,
    _class: JClass,
    yaml: JString,
) -> jstring {
    let text = read(&mut env, yaml).unwrap_or_default();
    help(&mut env, clash_validate(&text))
}

#[no_mangle]
pub extern "system" fn Java_io_netless_app_engine_NativeEngine_nativeInstallScript(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    help(
        &mut env,
        json!({
            "ok": true,
            "script": netless_server::INSTALL_SCRIPT,
            "version": netless_server::INSTALL_VERSION,
            "os": netless_server::SUPPORTED_OS,
        })
        .to_string(),
    )
}

#[no_mangle]
pub extern "system" fn Java_io_netless_app_engine_NativeEngine_nativeSshCommand(
    mut env: JNIEnv,
    _class: JClass,
    host: JString,
    user: JString,
    action: JString,
) -> jstring {
    let host = read(&mut env, host).unwrap_or_default();
    let user = read(&mut env, user).unwrap_or_default();
    let action = read(&mut env, action).unwrap_or_default();
    let result = netless_server::ServerProfile::new(
        &host,
        &user,
        netless_server::SshAuth::Password("netless-placeholder".into()),
    )
    .and_then(|profile| {
        let action = match action.as_str() {
            "install" => netless_server::Action::Install,
            "restart" => netless_server::Action::Restart,
            "update" => netless_server::Action::Update,
            "remove" => netless_server::Action::Remove,
            "status" => netless_server::Action::Status,
            "logs" => netless_server::Action::Logs,
            _ => return Err(netless_core::Error::Protocol("unknown action".into())),
        };
        netless_server::ssh_argv(&profile, action)
    });
    match result {
        Ok(argv) => help(
            &mut env,
            json!({ "ok": true, "command": argv.join(" ") }).to_string(),
        ),
        Err(error) => help(
            &mut env,
            json!({ "ok": false, "code": error.code(), "error": error.to_string() }).to_string(),
        ),
    }
}

#[no_mangle]
pub extern "system" fn Java_io_netless_app_engine_NativeEngine_nativeStart(
    mut env: JNIEnv,
    _class: JClass,
    transport_id: JString,
    config_json: JString,
) -> jstring {
    let id = read(&mut env, transport_id).unwrap_or_default();
    let config = read(&mut env, config_json).unwrap_or_else(|| "{}".into());
    let result = (|| {
        let registry = registry();
        let transport = registry.get(&id)?;
        let config = config_from_json(&config).map_err(netless_core::Error::Protocol)?;
        transport.validate(&config)?;
        let handle = transport.start(&config, &StartOptions::default())?;
        let token = next_token();
        let status = handle.status();
        running()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(token.clone(), handle);
        Ok::<_, netless_core::Error>(json!({
            "ok": true,
            "token": token,
            "status": status,
        }))
    })();
    match result {
        Ok(value) => help(&mut env, value.to_string()),
        Err(error) => help(
            &mut env,
            json!({ "ok": false, "code": error.code(), "error": error.to_string() }).to_string(),
        ),
    }
}

#[no_mangle]
pub extern "system" fn Java_io_netless_app_engine_NativeEngine_nativeStatus(
    mut env: JNIEnv,
    _class: JClass,
    token: JString,
) -> jstring {
    let token = read(&mut env, token).unwrap_or_default();
    let value = running()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&token)
        .map(|handle| handle.status());
    match value {
        Some(status) => help(
            &mut env,
            json!({ "ok": true, "status": status }).to_string(),
        ),
        None => help(
            &mut env,
            json!({ "ok": false, "code": "E_UNKNOWN_SESSION", "error": "session not found" })
                .to_string(),
        ),
    }
}

#[no_mangle]
pub extern "system" fn Java_io_netless_app_engine_NativeEngine_nativeStop(
    mut env: JNIEnv,
    _class: JClass,
    token: JString,
) -> jstring {
    let token = read(&mut env, token).unwrap_or_default();
    let handle = running()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&token);
    match handle {
        Some(handle) => {
            handle.stop();
            help(&mut env, json!({ "ok": true }).to_string())
        }
        None => help(
            &mut env,
            json!({ "ok": false, "code": "E_UNKNOWN_SESSION", "error": "session not found" })
                .to_string(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_known_and_unknown_transport() {
        let ok = validate_json("dpi.local", r#"{"preset":"general"}"#);
        assert!(ok.contains("\"ok\":true"));
        let missing = validate_json("nope", "{}");
        assert!(missing.contains("E_UNKNOWN_TRANSPORT"));
    }

    #[test]
    fn reports_bad_config_as_json_error() {
        let result = validate_json("dpi.local", r#"{"preset":"nope"}"#);
        assert!(result.contains("\"ok\":false"));
        assert!(result.contains("E_CONFIG"));
    }

    #[test]
    fn clash_validation_is_structured() {
        let result = clash_validate("proxies: []\nrules: []\n");
        assert!(result.contains("\"ok\":false"));
    }
}

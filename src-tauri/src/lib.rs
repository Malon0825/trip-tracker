use od_store::App;
use serde_json::{json, Value};
use std::{collections::BTreeMap, path::Path, sync::Mutex};
use tauri::Manager;

#[cfg(all(feature = "dev-ai", not(debug_assertions)))]
compile_error!("the development AI must not be in a release build");

/// The screens and the background job share one process, so one lock keeps their work in order.
static APP: Mutex<Option<App>> = Mutex::new(None);

/// A second connection to the same database for work that waits for the internet, so the screen never waits for it.
/// Always lock NET before APP.
static NET: Mutex<Option<App>> = Mutex::new(None);
const SLOW: &[&str] = &["sync", "prepare", "ai_test", "places_download", "pair_create", "pair_join", "unpair"];

fn lock<T>(m: &Mutex<Option<App>>, dir: &Path, f: impl FnOnce(&mut App) -> Result<T, String>) -> Result<T, String> {
    let mut g = m.lock().unwrap_or_else(|p| p.into_inner());
    if g.is_none() { *g = Some(App::open(dir)?); }
    let a = g.as_mut().ok_or("not open")?; a.recover(); f(a)
}
fn with<T>(dir: &Path, f: impl FnOnce(&mut App) -> Result<T, String>) -> Result<T, String> { lock(&APP, dir, f) }
/// Runs one command on the right connection. Keys live in memory, so a change made on one side is copied to the other.
fn run_cmd(dir: &Path, cmd: &str, args: &Value) -> Result<Value, String> {
    if SLOW.contains(&cmd) {
        return lock(&NET, dir, |n| {
            n.secrets = with(dir, |a| Ok(a.secrets.clone()))?; n.secrets_changed = false; let before = n.secrets.clone();
            let r = n.api(cmd, args); let after = n.secrets.clone();
            if before != after { with(dir, |a| { for k in before.keys().chain(after.keys()) { if before.get(k) != after.get(k) { match after.get(k) { Some(v) => { a.secrets.insert(k.clone(), v.clone()); } None => { a.secrets.remove(k); } } } } a.secrets_changed = true; Ok(()) })?; }
            r
        })
    }
    // these replace or remove whole days, so nothing may be syncing meanwhile
    if matches!(cmd, "restore" | "delete_day" | "theme") { return lock(&NET, dir, |_| with(dir, |a| a.api(cmd, args))) }
    with(dir, |a| a.api(cmd, args))
}

#[cfg(target_os = "android")]
mod android {
    use super::*;
    use jni::{objects::{JClass, JString}, sys::jstring, JNIEnv};

    /// Called by Kotlin's background job with no screen open. Returns {ok|error}.
    #[no_mangle]
    pub extern "system" fn Java_com_ourdays_app_Native_api(mut env: JNIEnv, _c: JClass, dir: JString, secrets: JString, cmd: JString, args: JString) -> jstring {
        let mut s = |x: &JString| -> String { env.get_string(x).map(|s| s.into()).unwrap_or_default() };
        let (dir, secrets, cmd, args) = (s(&dir), s(&secrets), s(&cmd), s(&args));
        let r = std::panic::catch_unwind(|| { with(Path::new(&dir), |a| { if a.secrets.is_empty() { a.secrets = serde_json::from_str(&secrets).unwrap_or_default(); } Ok(()) })?; run_cmd(Path::new(&dir), &cmd, &serde_json::from_str(&args).unwrap_or(Value::Null)) });
        let v = match r { Ok(Ok(v)) => json!({"ok": v}), Ok(Err(x)) => json!({"error": x}), Err(_) => json!({"error": "crashed"}) };
        env.new_string(v.to_string()).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
    }
}

#[cfg(target_os = "android")]
struct Phone(tauri::plugin::PluginHandle<tauri::Wry>);
#[cfg(target_os = "android")]
fn phone_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::new("phone").setup(|app, api| { let h = api.register_android_plugin("com.ourdays.app", "PhonePlugin")?; app.manage(Phone(h)); Ok(()) }).build()
}
/// Things only the phone can do: permissions, recorder, photos, sharing files.
#[cfg(target_os = "android")]
fn phone_call(app: &tauri::AppHandle, cmd: &str, args: Value) -> Result<Value, String> {
    app.state::<Phone>().0.run_mobile_plugin::<Value>(cmd, args).map_err(|e| e.to_string())
}
#[cfg(not(target_os = "android"))]
fn phone_call(_: &tauri::AppHandle, _: &str, _: Value) -> Result<Value, String> { Err("Only on the phone".into()) }

fn dir(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> { app.path().app_data_dir().map_err(|e| e.to_string()) }

#[tauri::command(async)]
fn api(app: tauri::AppHandle, cmd: String, args: Value) -> Result<Value, String> {
    let d = dir(&app)?;
    static LOADED: std::sync::Once = std::sync::Once::new();
    let mut load: Option<BTreeMap<String, String>> = None;
    LOADED.call_once(|| if let Ok(v) = phone_call(&app, "secretsGet", json!({})) { load = v["json"].as_str().and_then(|s| serde_json::from_str(s).ok()); });
    if let Some(l) = load { with(&d, |a| { if !a.secrets_changed { a.secrets = l; } Ok(()) })?; }
    let r = run_cmd(&d, &cmd, &args);
    let changed = with(&d, |a| Ok(std::mem::take(&mut a.secrets_changed).then(|| a.secrets.clone())))?;
    if let Some(s) = changed { phone_call(&app, "secretsSet", json!({"json": serde_json::to_string(&s).unwrap_or_default()}))?; }
    r
}
#[tauri::command(async)]
fn phone(app: tauri::AppHandle, cmd: String, args: Value) -> Result<Value, String> {
    if cmd.starts_with("secrets") { return Err("not allowed".into()) }
    phone_call(&app, &cmd, args)
}
#[tauri::command]
fn data_dir(app: tauri::AppHandle) -> Result<String, String> { Ok(dir(&app)?.to_string_lossy().into_owned()) }

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |i| {
        // never blocks: the lock may be held by the code that failed
        if let Ok(g) = APP.try_lock() { if let Some(a) = g.as_ref() { a.log("error", "crash", json!({"at": i.location().map(|l| format!("{}:{}", l.file(), l.line()))}), None); } }
        hook(i)
    }));
    let b = tauri::Builder::default();
    #[cfg(target_os = "android")]
    let b = b.plugin(phone_plugin());
    b.invoke_handler(tauri::generate_handler![api, phone, data_dir]).run(tauri::generate_context!()).expect("could not start");
}

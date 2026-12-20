#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod protection;
use protection::Protection;
use serde::{Deserialize, Serialize};
use std::{borrow::Cow, fs, io::Write, path::{Path, PathBuf}, time::{Duration, Instant}};
use tao::{
    dpi::{LogicalPosition, LogicalSize, PhysicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Window, WindowBuilder},
};
use wry::{Rect, WebView, WebViewBuilder};

const HOME: &str = "https://www.google.com/";
const BAR_HEIGHT: f64 = 84.0;
const UI_URL: &str = "tecnicom-ui://localhost/";
fn is_ui_url(s: &str) -> bool {
    matches!(s, "tecnicom-ui://localhost/" | "tecnicom-ui://localhost" | "http://tecnicom-ui.localhost/" | "http://tecnicom-ui.localhost" | "https://tecnicom-ui.localhost/" | "https://tecnicom-ui.localhost")
}
fn log_ui(line: &str) {
    if let Ok(mut log) = fs::OpenOptions::new().create(true).append(true).open(data_dir().join("interfaz.log")) {
        let _ = writeln!(log, "{line}");
    }
}
const FAVORITES_HEIGHT: f64 = 220.0;

#[derive(Clone, Serialize, Deserialize)]
struct Favorite { title: String, url: String }
#[derive(Deserialize)]
struct Command { action: String, #[serde(default)] value: String }
#[derive(Serialize)]
struct TabInfo { title: String, url: String }
#[derive(Serialize)]
struct UiState<'a> {
    tabs: Vec<TabInfo>,
    active: usize,
    favorites: &'a [Favorite],
    favorites_open: bool,
    status: &'a str,
    protection: bool,
    blocked: usize,
}
struct Tab { webview: WebView, url: String }

fn normalize(input: &str) -> Option<String> {
    let s = input.trim();
    if s.is_empty() { return None; }
    if s.starts_with("http://") || s.starts_with("https://") {
        return url::Url::parse(s).ok().filter(|u| u.host_str().is_some()).map(|u| u.to_string());
    }
    if s.contains("://") || s.starts_with("javascript:") || s.starts_with("data:") || s.starts_with("file:") {
        return None;
    }
    if !s.chars().any(char::is_whitespace) && (s.contains('.') || s.starts_with("localhost:") || s == "localhost") {
        return url::Url::parse(&format!("https://{s}")).ok().filter(|u| u.host_str().is_some()).map(|u| u.to_string());
    }
    let query: String = url::form_urlencoded::byte_serialize(s.as_bytes()).collect();
    Some(format!("https://www.google.com/search?q={query}"))
}

fn is_web_url(s: &str) -> bool {
    url::Url::parse(s).map(|u| matches!(u.scheme(), "http" | "https") && u.host_str().is_some()).unwrap_or(false)
}

fn data_dir() -> PathBuf {
    std::env::current_exe().ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from(".")).join("Datos")
}

fn rects(size: PhysicalSize<u32>, scale: f64, favorites_open: bool) -> (Rect, Rect) {
    let scale = scale.max(0.1);
    let w = (size.width as f64 / scale).max(1.0);
    let h = (size.height as f64 / scale).max(1.0);
    let requested = BAR_HEIGHT + if favorites_open { FAVORITES_HEIGHT } else { 0.0 };
    let top = requested.min((h - 1.0).max(1.0));
    (
        Rect { position: LogicalPosition::new(0.0, 0.0).into(), size: LogicalSize::new(w, top).into() },
        Rect { position: LogicalPosition::new(0.0, top).into(), size: LogicalSize::new(w, (h-top).max(1.0)).into() },
    )
}

fn create_tab(window: &Window, address: &str, favorites_open: bool, protection: &Protection) -> Result<Tab, Box<dyn std::error::Error>> {
    let (_, content) = rects(window.inner_size(), window.scale_factor(), favorites_open);
    // Child webviews have independent coordinates within the window.
    let popup = protection.clone();
    let view = WebViewBuilder::new()
        .with_bounds(content)
        .with_new_window_req_handler(move |_| popup.allow_popup())
        .with_navigation_handler(|url| is_web_url(&url) || url == "about:blank")
        .with_url("about:blank")
        .build_as_child(window)?;
    protection.install(&view)?;
    view.load_url(address)?;
    Ok(Tab { webview: view, url: address.to_owned() })
}

fn layout(window: &Window, toolbar: &WebView, tabs: &[Tab], open: bool) {
    let (bar, _) = rects(window.inner_size(), window.scale_factor(), open);
    let _ = toolbar.set_bounds(bar);
    for tab in tabs {
        let (_, content) = rects(window.inner_size(), window.scale_factor(), open);
        let _ = tab.webview.set_bounds(content);
    }
}

fn update_toolbar(toolbar: &WebView, tabs: &[Tab], active: usize, favorites: &[Favorite], open: bool, status: &str, protection: &Protection) {
    let state = UiState {
        tabs: tabs.iter().map(|tab| TabInfo {
            title: url::Url::parse(&tab.url).ok().and_then(|u| u.host_str().map(str::to_owned)).unwrap_or_else(|| "Nueva pestaña".into()),
            url: tab.url.clone(),
        }).collect(),
        active, favorites, favorites_open: open, status, protection: protection.is_enabled(), blocked: protection.total(),
    };
    if let Ok(json) = serde_json::to_string(&state) {
        let _ = toolbar.evaluate_script(&format!("if(typeof render==='function')render({json})"));
    }
}

fn save_favorites(path: &Path, favorites: &[Favorite]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(favorites).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

fn main() {
    if let Err(e) = run() {
        let _ = fs::write(data_dir().join("error_inicio.txt"), e.to_string());
        eprintln!("Tecnicom Browser: {e}");
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let data = data_dir();
    fs::create_dir_all(&data)?;
    let _ = fs::write(data.join("interfaz.log"), "Tecnicom Browser 0.2.2\n");
    let protection = Protection::load(&data);
    // Set this before creating any WebView2 environment.
    std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", data.join("WebView2"));
    let path = data.join("favoritos.json");
    let mut favorites: Vec<Favorite> = fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    favorites.retain(|f| is_web_url(&f.url));

    // Tao 0.30 creates typed event loops through EventLoopBuilder.
    let event_loop = EventLoopBuilder::<String>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title("Tecnicom Browser 0.2.2")
        .with_min_inner_size(LogicalSize::new(640.0, 400.0))
        .with_inner_size(LogicalSize::new(1200.0, 800.0))
        .build(&event_loop).expect("No se pudo crear la ventana");
    let (bar, _) = rects(window.inner_size(), window.scale_factor(), false);
    let proxy = event_loop.create_proxy();
    // Wry serves the embedded document through its virtual origin (no server or network).
    let toolbar = WebViewBuilder::new()
        .with_bounds(bar)
        .with_custom_protocol("tecnicom-ui".into(), |_id, request| {
            if request.uri().path() == "/" {
                log_ui("Documento de interfaz solicitado");
                wry::http::Response::builder()
                    .header("Content-Type", "text/html; charset=utf-8")
                    .header("Cache-Control", "no-store")
                    .body(Cow::Borrowed(include_bytes!("toolbar.html").as_slice()))
                    .expect("Respuesta HTML estática")
            } else {
                wry::http::Response::builder().status(404).body(Cow::Borrowed(&[][..])).unwrap()
            }
        })
        .with_url(UI_URL)
        .with_navigation_handler(|url| {
            let allowed = url == "about:blank" || is_ui_url(&url);
            log_ui(&format!("Navegación de interfaz: {url} permitida={allowed}"));
            allowed
        })
        .with_new_window_req_handler(|_| false)
        .with_ipc_handler(move |request| {
            if is_ui_url(&request.uri().to_string()) {
                let _ = proxy.send_event(request.body().to_string());
            } else {
                log_ui("IPC descartado: origen ajeno a la interfaz");
            }
        })
        .build_as_child(&window)?;
    let mut tabs = vec![create_tab(&window, HOME, false, &protection)?];
    let mut active = 0usize;
    let mut open = false;
    let mut ui_ready = false;
    let mut retry = false;
    let mut next_tick = Instant::now() + Duration::from_secs(1);
    let started = Instant::now();
    let mut last_count = 0;
    update_toolbar(&toolbar, &tabs, active, &favorites, open, "", &protection);

    event_loop.run(move |event: Event<'_, String>, _, control_flow| {
        // Do not poll continuously; one tick per second updates the address and counter.
        if Instant::now() >= next_tick {
            next_tick = Instant::now() + Duration::from_secs(1);
            if !ui_ready && !retry && started.elapsed() >= Duration::from_secs(4) {
                retry = true;
                log_ui("Sin confirmación de inicio. Reintentando interfaz.");
                let _ = toolbar.load_url("http://tecnicom-ui.localhost/");
            }
            if !ui_ready && started.elapsed() >= Duration::from_secs(9) {
                window.set_title("Tecnicom Browser 0.2.2 — Interfaz no lista (ver Datos/interfaz.log)");
            }
            let mut changed = false;
            if let Ok(url) = tabs[active].webview.url() {
                if is_web_url(&url) && tabs[active].url != url { tabs[active].url = url; changed = true; }
            }
            protection.cosmetic(&tabs[active].webview);
            let count = protection.total();
            if count != last_count { last_count = count; changed = true; }
            if changed && ui_ready { update_toolbar(&toolbar, &tabs, active, &favorites, open, "", &protection); }
        }
        *control_flow = ControlFlow::WaitUntil(next_tick);
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *control_flow = ControlFlow::Exit,
            Event::WindowEvent { event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }, .. } => {
                layout(&window, &toolbar, &tabs, open);
            }
            Event::UserEvent(payload) => {
                let Ok(cmd) = serde_json::from_str::<Command>(&payload) else { return; };
                let mut status = String::new();
                match cmd.action.as_str() {
                    "ready" => {
                        if !ui_ready { log_ui("Interfaz lista: IPC recibido"); }
                        ui_ready = true;
                        window.set_title("Tecnicom Browser 0.2.2");
                        layout(&window, &toolbar, &tabs, open);
                    }
                    "protection" => {
                        protection.toggle();
                        protection.cosmetic(&tabs[active].webview);
                        let _ = tabs[active].webview.evaluate_script("location.reload()");
                    }
                    "favorites" => { open = !open; layout(&window, &toolbar, &tabs, open); }
                    "new" => {
                        match create_tab(&window, HOME, open, &protection) {
                            Ok(tab) => {
                                let _ = tabs[active].webview.set_visible(false);
                                tabs.push(tab);
                                active = tabs.len()-1;
                            }
                            Err(err) => status = format!("No se pudo abrir la pestaña: {err}"),
                        }
                    }
                    "switch" => {
                        if let Ok(index) = cmd.value.parse::<usize>() {
                            if index < tabs.len() && index != active {
                                let _ = tabs[active].webview.set_visible(false);
                                active = index;
                                let _ = tabs[active].webview.set_visible(true);
                            }
                        }
                    }
                    "close" => {
                        if let Ok(index) = cmd.value.parse::<usize>() {
                            if index < tabs.len() {
                                if tabs.len() == 1 {
                                    // Keep one tab even if opening a replacement would fail.
                                    if tabs[0].webview.load_url(HOME).is_ok() { tabs[0].url = HOME.into(); }
                                } else {
                                    tabs.remove(index);
                                    if index < active { active -= 1; }
                                    active = active.min(tabs.len()-1);
                                    for (i, tab) in tabs.iter().enumerate() { let _ = tab.webview.set_visible(i == active); }
                                }
                            }
                        }
                    }
                    "go" | "home" => {
                        let input = if cmd.action == "home" { HOME } else { cmd.value.as_str() };
                        if let Some(address) = normalize(input) {
                            match tabs[active].webview.load_url(&address) {
                                Ok(()) => { tabs[active].url = address; if open { open = false; layout(&window, &toolbar, &tabs, open); } }
                                Err(err) => status = format!("No se pudo navegar: {err}"),
                            }
                        } else { status = "Dirección no válida".into(); }
                    }
                    "back" => { let _ = tabs[active].webview.evaluate_script("history.back()"); }
                    "forward" => { let _ = tabs[active].webview.evaluate_script("history.forward()"); }
                    "reload" => { let _ = tabs[active].webview.evaluate_script("location.reload()"); }
                    "bookmark" => {
                        let url = tabs[active].webview.url().ok().filter(|s| is_web_url(s)).unwrap_or_else(|| tabs[active].url.clone());
                        let mut next = favorites.clone();
                        if let Some(index) = next.iter().position(|f| f.url == url) { next.remove(index); }
                        else if is_web_url(&url) { next.push(Favorite { title: url.clone(), url: url.clone() }); }
                        match save_favorites(&path, &next) {
                            Ok(()) => { favorites = next; tabs[active].url = url; }
                            Err(err) => status = format!("No se pudieron guardar los favoritos: {err}"),
                        }
                    }
                    "removeBookmark" => {
                        let mut next = favorites.clone();
                        next.retain(|f| f.url != cmd.value);
                        match save_favorites(&path, &next) {
                            Ok(()) => favorites = next,
                            Err(err) => status = format!("No se pudieron guardar los favoritos: {err}"),
                        }
                    }
                    _ => {}
                }
                update_toolbar(&toolbar, &tabs, active, &favorites, open, &status, &protection);
            }
            _ => {}
        }
    });
    // Works whether the platform's run() is diverging or returns unit.
    #[allow(unreachable_code)]
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalizes_addresses_and_search() {
        assert_eq!(normalize("example.com").as_deref(), Some("https://example.com/"));
        assert_eq!(normalize("https://example.com/a").as_deref(), Some("https://example.com/a"));
        assert!(normalize("hola mundo").unwrap().contains("search?q=hola+mundo"));
        assert!(normalize("javascript:alert(1)").is_none());
        assert!(normalize("file:///C:/test").is_none());
        assert!(normalize(" ").is_none());
    }
}

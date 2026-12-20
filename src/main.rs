#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}};
use tao::{
    dpi::{LogicalPosition, LogicalSize, PhysicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Window, WindowBuilder},
};
use wry::{Rect, WebView, WebViewBuilder};

const HOME: &str = "https://www.google.com/";
const BAR_HEIGHT: f64 = 84.0;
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

fn create_tab(window: &Window, address: &str, favorites_open: bool) -> wry::Result<Tab> {
    let (_, content) = rects(window.inner_size(), window.scale_factor(), favorites_open);
    // Child webviews have independent coordinates within the window.
    let view = WebViewBuilder::new()
        .with_bounds(content)
        .with_navigation_handler(|url| is_web_url(&url) || url == "about:blank")
        .with_url(address)
        .build_as_child(window)?;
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

fn update_toolbar(toolbar: &WebView, tabs: &[Tab], active: usize, favorites: &[Favorite], open: bool, status: &str) {
    let state = UiState {
        tabs: tabs.iter().map(|tab| TabInfo {
            title: url::Url::parse(&tab.url).ok().and_then(|u| u.host_str().map(str::to_owned)).unwrap_or_else(|| "Nueva pestaña".into()),
            url: tab.url.clone(),
        }).collect(),
        active, favorites, favorites_open: open, status,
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

fn run() -> wry::Result<()> {
    let data = data_dir();
    let _ = fs::create_dir_all(&data);
    // Set this before creating any WebView2 environment.
    std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", data.join("WebView2"));
    let path = data.join("favoritos.json");
    let mut favorites: Vec<Favorite> = fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    favorites.retain(|f| is_web_url(&f.url));

    // Tao 0.30 creates typed event loops through EventLoopBuilder.
    let event_loop = EventLoopBuilder::<String>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title("Tecnicom Browser 0.2.1")
        .with_min_inner_size(LogicalSize::new(640.0, 400.0))
        .with_inner_size(LogicalSize::new(1200.0, 800.0))
        .build(&event_loop).expect("No se pudo crear la ventana");
    let (bar, _) = rects(window.inner_size(), window.scale_factor(), false);
    let proxy = event_loop.create_proxy();
    let toolbar = WebViewBuilder::new()
        .with_bounds(bar)
        .with_html(include_str!("toolbar.html"))
        .with_navigation_handler(|url| url == "about:blank")
        // Only the local toolbar receives an IPC handler; site views do not.
        .with_ipc_handler(move |request| { let _ = proxy.send_event(request.body().to_string()); })
        .build_as_child(&window)?;
    let mut tabs = vec![create_tab(&window, HOME, false)?];
    let mut active = 0usize;
    let mut open = false;
    update_toolbar(&toolbar, &tabs, active, &favorites, open, "");

    event_loop.run(move |event: Event<'_, String>, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *control_flow = ControlFlow::Exit,
            Event::WindowEvent { event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }, .. } => {
                layout(&window, &toolbar, &tabs, open);
            }
            Event::UserEvent(payload) => {
                let Ok(cmd) = serde_json::from_str::<Command>(&payload) else { return; };
                let mut status = String::new();
                match cmd.action.as_str() {
                    "ready" => {}
                    "favorites" => { open = !open; layout(&window, &toolbar, &tabs, open); }
                    "new" => {
                        match create_tab(&window, HOME, open) {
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
                update_toolbar(&toolbar, &tabs, active, &favorites, open, &status);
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

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
use tao::{dpi::{LogicalPosition, LogicalSize, Rect}, event::{Event, WindowEvent}, event_loop::{ControlFlow, EventLoop}, window::WindowBuilder};
use wry::{WebView, WebViewBuilder};

const HOME: &str = "https://www.google.com/";
const BAR_HEIGHT: f64 = 84.0;

#[derive(Clone, Serialize, Deserialize)]
struct Favorite { title: String, url: String }
#[derive(Deserialize)]
struct Command { action: String, #[serde(default)] value: String }
#[derive(Serialize)]
struct TabInfo { title: String, url: String }
#[derive(Serialize)]
struct UiState<'a> { tabs: Vec<TabInfo>, active: usize, favorites: &'a [Favorite] }
struct Tab { webview: WebView, url: String }

fn normalize(input: &str) -> Option<String> {
    let s = input.trim();
    if s.is_empty() { return None; }
    if let Ok(u) = url::Url::parse(s) {
        return if matches!(u.scheme(), "https" | "http") { Some(u.to_string()) } else { None };
    }
    if s.contains(' ') || !s.contains('.') {
        let q: String = url::form_urlencoded::byte_serialize(s.as_bytes()).collect();
        return Some(format!("https://www.google.com/search?q={q}"));
    }
    Some(format!("https://{s}"))
}
fn data_file() -> PathBuf {
    let root = std::env::current_exe().ok().and_then(|p| p.parent().map(|x| x.to_path_buf())).unwrap_or_else(|| PathBuf::from("."));
    let data = root.join("Datos");
    let _ = fs::create_dir_all(&data);
    data.join("favoritos.json")
}
fn bounds(size: tao::dpi::PhysicalSize<u32>, scale: f64) -> Rect {
    let w = size.width as f64 / scale;
    let h = size.height as f64 / scale;
    Rect { position: LogicalPosition::new(0.0, BAR_HEIGHT).into(), size: LogicalSize::new(w.max(1.0), (h-BAR_HEIGHT).max(1.0)).into() }
}
fn toolbar_bounds(size: tao::dpi::PhysicalSize<u32>, scale: f64) -> Rect {
    Rect { position: LogicalPosition::new(0.0, 0.0).into(), size: LogicalSize::new((size.width as f64/scale).max(1.0), BAR_HEIGHT).into() }
}
fn create_tab(window: &tao::window::Window, rect: Rect, address: &str) -> wry::Result<Tab> {
    let view = WebViewBuilder::new().with_bounds(rect).with_url(address).build(window)?;
    Ok(Tab { webview: view, url: address.to_owned() })
}
fn update_toolbar(toolbar: &WebView, tabs: &[Tab], active: usize, favorites: &[Favorite]) {
    let state = UiState { tabs: tabs.iter().enumerate().map(|(i,t)| TabInfo { title: if i==active { "Pestaña actual".into() } else { format!("Pestaña {}",i+1) }, url:t.url.clone() }).collect(), active, favorites };
    if let Ok(json) = serde_json::to_string(&state) { let _ = toolbar.evaluate_script(&format!("render({json})")); }
}
fn main() -> wry::Result<()> {
    let event_loop = EventLoop::<String>::with_user_event();
    let window = WindowBuilder::new().with_title("Tecnicom Browser 0.2.0").with_inner_size(LogicalSize::new(1200.0, 800.0)).build(&event_loop).expect("No se pudo crear la ventana");
    let scale = window.scale_factor();
    let size = window.inner_size();
    let proxy = event_loop.create_proxy();
    let toolbar = WebViewBuilder::new()
        .with_bounds(toolbar_bounds(size, scale))
        .with_html(include_str!("toolbar.html"))
        .with_ipc_handler(move |request| { let _ = proxy.send_event(request.body().to_string()); })
        .build(&window)?;
    let mut tabs = vec![create_tab(&window, bounds(size, scale), HOME)?];
    let mut active = 0usize;
    let path = data_file();
    let mut favorites: Vec<Favorite> = fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    update_toolbar(&toolbar, &tabs, active, &favorites);
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *control_flow = ControlFlow::Exit,
            Event::WindowEvent { event: WindowEvent::Resized(size), .. } => {
                let rect = bounds(size, window.scale_factor());
                let _ = toolbar.set_bounds(toolbar_bounds(size, window.scale_factor()));
                for tab in &tabs { let _ = tab.webview.set_bounds(rect); }
            }
            Event::UserEvent(payload) => {
                if let Ok(cmd) = serde_json::from_str::<Command>(&payload) {
                    match cmd.action.as_str() {
                        "new" => { if let Ok(tab) = create_tab(&window, bounds(window.inner_size(), window.scale_factor()), HOME) { let _ = tabs[active].webview.set_visible(false); tabs.push(tab); active=tabs.len()-1; } }
                        "switch" => { if let Ok(index) = cmd.value.parse::<usize>() { if index<tabs.len() && index!=active { let _ = tabs[active].webview.set_visible(false); active=index; let _ = tabs[active].webview.set_visible(true); } } }
                        "close" => { if let Ok(index) = cmd.value.parse::<usize>() { if index<tabs.len() { tabs.remove(index); if tabs.is_empty() { if let Ok(tab) = create_tab(&window, bounds(window.inner_size(), window.scale_factor()), HOME) { tabs.push(tab); } } active=active.min(tabs.len().saturating_sub(1)); for (i,tab) in tabs.iter().enumerate() { let _ = tab.webview.set_visible(i==active); } } } }
                        "go" | "home" => { let input=if cmd.action=="home" {HOME} else {cmd.value.as_str()}; if let Some(address)=normalize(input) { if let Some(tab)=tabs.get_mut(active) { if tab.webview.load_url(&address).is_ok() { tab.url=address; } } } }
                        "back" => { let _ = tabs[active].webview.evaluate_script("history.back()"); }
                        "forward" => { let _ = tabs[active].webview.evaluate_script("history.forward()"); }
                        "reload" => { let _ = tabs[active].webview.evaluate_script("location.reload()"); }
                        "bookmark" => { let url=tabs[active].url.clone(); if let Some(index)=favorites.iter().position(|f| f.url==url) { favorites.remove(index); } else { favorites.push(Favorite{title:url.clone(),url}); } if let Ok(s)=serde_json::to_string_pretty(&favorites) { let _=fs::write(&path,s); } }
                        "removeBookmark" => { favorites.retain(|f| f.url!=cmd.value); if let Ok(s)=serde_json::to_string_pretty(&favorites) { let _=fs::write(&path,s); } }
                        _ => {}
                    }
                    if !tabs.is_empty() { update_toolbar(&toolbar, &tabs, active, &favorites); }
                }
            }
            _ => {}
        }
    });
}

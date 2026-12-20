#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tao::{
    event::{ElementState, Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    keyboard::{KeyCode, ModifiersState, PhysicalKey},
    window::WindowBuilder,
};
use wry::WebViewBuilder;

const HOME: &str = "https://www.google.com/";

fn normalize_address(input: &str) -> Option<String> {
    let value = input.trim();
    if value.is_empty() { return None; }
    if let Ok(parsed) = url::Url::parse(value) {
        if matches!(parsed.scheme(), "https" | "http") { return Some(parsed.to_string()); }
        return None;
    }
    if value.contains(' ') || !value.contains('.') {
        let query: String = url::form_urlencoded::byte_serialize(value.as_bytes()).collect();
        return Some(format!("https://www.google.com/search?q={query}"));
    }
    Some(format!("https://{value}"))
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Tecnicom Browser 0.1.1 — Ctrl+L: dirección | Alt+←/→: historial | Ctrl+R: recargar")
        .with_inner_size(tao::dpi::LogicalSize::new(1200.0, 800.0))
        .build(&event_loop)
        .expect("No se pudo crear la ventana");

    let webview = WebViewBuilder::new()
        .with_url(HOME)
        .build(&window)?;

    let mut modifiers = ModifiersState::empty();
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent { event, .. } = event {
            match event {
                WindowEvent::CloseRequested => *control_flow = ControlFlow::Exit,
                WindowEvent::ModifiersChanged(new_modifiers) => {
                    modifiers = new_modifiers.state();
                }
                WindowEvent::KeyboardInput { event: key_event, .. }
                    if key_event.state == ElementState::Pressed && !key_event.repeat =>
                {
                    if let PhysicalKey::Code(key) = key_event.physical_key {
                        if modifiers.control_key() && key == KeyCode::KeyL {
                            if let Some(address) = tinyfiledialogs::input_box(
                                "Tecnicom Browser", "Escribe una URL o una búsqueda", "https://"
                            ) {
                                if let Some(url) = normalize_address(&address) {
                                    let _ = webview.load_url(&url);
                                }
                            }
                        } else if modifiers.control_key() && key == KeyCode::KeyR {
                            let _ = webview.evaluate_script("window.location.reload()");
                        } else if modifiers.alt_key() && key == KeyCode::ArrowLeft {
                            let _ = webview.evaluate_script("history.back()");
                        } else if modifiers.alt_key() && key == KeyCode::ArrowRight {
                            let _ = webview.evaluate_script("history.forward()");
                        } else if modifiers.control_key() && key == KeyCode::KeyH {
                            let _ = webview.load_url(HOME);
                        }
                    }
                }
                _ => {}
            }
        }
    });
}

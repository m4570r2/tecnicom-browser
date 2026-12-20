// Native WebView2 network filter, independent of any extension.
use std::{collections::HashSet, fs, path::Path, sync::{Arc, atomic::{AtomicBool, AtomicUsize, Ordering}}};
use url::Url;
use webview2_com::{
    Microsoft::Web::WebView2::Win32::*,
    PermissionRequestedEventHandler, WebResourceRequestedEventHandler, take_pwstr,
};
use windows::{core::{Interface, PWSTR, w}, Win32::System::Com::IStream};
use wry::{WebView, WebViewExtWindows};

const DEFAULT_DOMAINS: &str = include_str!("blocked-domains.txt");

#[derive(Clone)]
pub struct Protection {
    domains: Arc<HashSet<String>>,
    pub enabled: Arc<AtomicBool>,
    pub count: Arc<AtomicUsize>,
}

fn domains_from(text: &str) -> HashSet<String> {
    text.lines().filter_map(|line| {
        let clean = line.split('#').next()?.trim().trim_end_matches('.').to_ascii_lowercase();
        if clean.is_empty() || !clean.contains('.') || !clean.chars().all(|c| c.is_ascii_alphanumeric() || c=='.' || c=='-') { return None; }
        Some(clean)
    }).collect()
}

fn matches_domain(domains: &HashSet<String>, address: &str) -> bool {
    let Ok(parsed) = Url::parse(address) else { return false; };
    if !matches!(parsed.scheme(), "http" | "https") { return false; }
    let Some(host) = parsed.host_str() else { return false; };
    let mut candidate = host.trim_end_matches('.');
    loop {
        if domains.contains(candidate) { return true; }
        let Some((_, rest)) = candidate.split_once('.') else { return false; };
        candidate = rest;
    }
}

impl Protection {
    pub fn load(data: &Path) -> Self {
        let mut domains = domains_from(DEFAULT_DOMAINS);
        let custom_path = data.join("bloqueo-dominios.txt");
        if !custom_path.exists() {
            let _ = fs::write(&custom_path, "# Dominios adicionales, uno por línea. Reinicia el navegador tras editar.\n");
        }
        if let Ok(custom) = fs::read_to_string(custom_path) { domains.extend(domains_from(&custom)); }
        Self {
            domains: Arc::new(domains),
            enabled: Arc::new(AtomicBool::new(true)),
            count: Arc::new(AtomicUsize::new(0)),
        }
    }

    pub fn is_enabled(&self) -> bool { self.enabled.load(Ordering::Relaxed) }
    pub fn total(&self) -> usize { self.count.load(Ordering::Relaxed) }
    pub fn toggle(&self) { self.enabled.fetch_xor(true, Ordering::Relaxed); }

    // Called before loading the first public URL on each content view.
    pub fn install(&self, view: &WebView) -> windows::core::Result<()> {
        // WebView2's COM objects and callbacks remain on the UI thread.
        unsafe {
            let core = view.controller().CoreWebView2()?;
            let env = core.cast::<ICoreWebView2_2>()?.Environment()?;
            core.AddWebResourceRequestedFilter(w!("http://*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
            core.AddWebResourceRequestedFilter(w!("https://*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
            let state = self.clone();
            let mut token = Default::default();
            let handler = WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()); };
                if !state.is_enabled() { return Ok(()); }
                let request = args.Request()?;
                let mut raw = PWSTR::null();
                request.Uri(&mut raw)?;
                let address = take_pwstr(raw);
                if matches_domain(&state.domains, &address) {
                    let response = env.CreateWebResourceResponse(
                        None::<&IStream>,
                        403,
                        w!("Blocked"),
                        w!("Content-Length: 0\r\nCache-Control: no-store"),
                    )?;
                    args.SetResponse(&response)?;
                    state.count.fetch_add(1, Ordering::Relaxed);
                }
                Ok(())
            }));
            core.add_WebResourceRequested(&handler, &mut token)?;

            // Notifications are denied independently of the advertising toggle.
            let mut permission_token = Default::default();
            let permission_handler = PermissionRequestedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut kind = Default::default();
                    args.PermissionKind(&mut kind)?;
                    if kind == COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS {
                        args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?;
                    }
                }
                Ok(())
            }));
            core.add_PermissionRequested(&permission_handler, &mut permission_token)?;
        }
        Ok(())
    }

    pub fn allow_popup(&self) -> bool {
        if self.is_enabled() {
            self.count.fetch_add(1, Ordering::Relaxed);
            false
        } else { true }
    }

    pub fn cosmetic(&self, view: &WebView) {
        let script = if self.is_enabled() {
            // Limited to recognizable ad-specific elements, not arbitrary dialogues.
            r#"(function(){const id='tecnicom-ad-style';if(document.getElementById(id)||!document.documentElement)return;const s=document.createElement('style');s.id=id;s.textContent='ins.adsbygoogle, [id^="google_ads_iframe"], iframe[src*="doubleclick.net"], iframe[src*="googlesyndication.com"], [data-ad-client], .ad-banner, .ad-popup, .ad-overlay { display:none!important; }';(document.head||document.documentElement).appendChild(s);})()"#
        } else {
            "document.getElementById('tecnicom-ad-style')?.remove()"
        };
        let _ = view.evaluate_script(script);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn domain_boundaries() {
        let d = domains_from("doubleclick.net\n# comment\n tracker.example\n");
        assert!(matches_domain(&d, "https://a.doubleclick.net/ad"));
        assert!(matches_domain(&d, "https://doubleclick.net/"));
        assert!(matches_domain(&d, "https://tracker.example/path"));
        assert!(!matches_domain(&d, "https://notdoubleclick.net/"));
        assert!(!matches_domain(&d, "https://doubleclick.net.example.org/"));
        assert!(!matches_domain(&d, "https://example.org/?ad=doubleclick.net"));
    }
}

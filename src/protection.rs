// Native WebView2 interception + Brave's adblock-rust rule engine.
use crate::settings::Settings;
use adblock::{Engine, FilterSet, request::Request};
use std::{cell::RefCell, collections::HashSet, rc::Rc, sync::{Arc, RwLock, atomic::{AtomicUsize, Ordering}}};
use url::Url;
use webview2_com::{Microsoft::Web::WebView2::Win32::*, PermissionRequestedEventHandler, WebResourceRequestedEventHandler, take_pwstr};
use windows::{core::{Interface, PWSTR, w}, Win32::System::Com::IStream};
use wry::{WebView, WebViewExtWindows};

const DEFAULT_DOMAINS: &str = include_str!("blocked-domains.txt");
const EASYLIST: &str = include_str!("filterlists/easylist.txt");
const EASYPRIVACY: &str = include_str!("filterlists/easyprivacy.txt");
const ANNOYANCES: &str = include_str!("filterlists/annoyances.txt");
const BASIC_CSS: &str = "ins.adsbygoogle, [id^=\"google_ads_iframe\"], iframe[src*=\"doubleclick.net\"], iframe[src*=\"googlesyndication.com\"], [data-ad-client], .ad-banner, .ad-popup, .ad-overlay { display:none!important; }";

#[derive(Clone)]
pub struct Protection {
    rules: Rc<RefCell<Engine>>,
    cfg: Arc<RwLock<Settings>>,
    count: Arc<AtomicUsize>,
    requests: Arc<AtomicUsize>,
    errors: Arc<AtomicUsize>,
    installed: Arc<AtomicUsize>,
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
    let Some(host) = parsed.host_str() else { return false; };
    let mut candidate = host.trim_end_matches('.');
    loop {
        if domains.contains(candidate) { return true; }
        let Some((_, rest)) = candidate.split_once('.') else { return false; };
        candidate = rest;
    }
}
fn compile(settings: &Settings) -> Engine {
    let mut filters = FilterSet::new(false);
    let mut domains = domains_from(&settings.custom_domains);
    if settings.ads {
        domains.extend(domains_from(DEFAULT_DOMAINS));
        filters.add_filter_list(EASYLIST.to_owned(), Default::default());
    }
    if settings.trackers { filters.add_filter_list(EASYPRIVACY.to_owned(), Default::default()); }
    if settings.annoyances { filters.add_filter_list(ANNOYANCES.to_owned(), Default::default()); }
    let rules = domains.iter().map(|d| format!("||{d}^")).collect::<Vec<_>>().join("\n");
    filters.add_filter_list(rules, Default::default());
    Engine::new_with_filter_set(filters)
}
fn active_for(settings: &Settings, source: &str) -> bool {
    settings.enabled && !matches_domain(&domains_from(&settings.allowlist), source)
}
fn request_kind(context: COREWEBVIEW2_WEB_RESOURCE_CONTEXT) -> &'static str {
    match context {
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT => "subdocument",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET => "stylesheet",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE => "image",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA => "media",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT => "font",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT => "script",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST | COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH => "xmlhttprequest",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_WEBSOCKET => "websocket",
        _ => "other",
    }
}
impl Protection {
    pub fn new(settings: Settings) -> Self {
        Self { rules: Rc::new(RefCell::new(compile(&settings))), cfg: Arc::new(RwLock::new(settings)),
            count: Arc::new(AtomicUsize::new(0)), requests: Arc::new(AtomicUsize::new(0)),
            errors: Arc::new(AtomicUsize::new(0)), installed: Arc::new(AtomicUsize::new(0)) }
    }
    pub fn apply(&self, settings: &Settings) {
        let old = self.cfg.read().unwrap_or_else(|e| e.into_inner()).clone();
        if old.ads != settings.ads || old.trackers != settings.trackers || old.annoyances != settings.annoyances || old.custom_domains != settings.custom_domains {
            *self.rules.borrow_mut() = compile(settings);
        }
        *self.cfg.write().unwrap_or_else(|e| e.into_inner()) = settings.clone();
    }
    pub fn total(&self) -> usize { self.count.load(Ordering::Relaxed) }
    pub fn requests(&self) -> usize { self.requests.load(Ordering::Relaxed) }
    pub fn errors(&self) -> usize { self.errors.load(Ordering::Relaxed) }
    pub fn installed(&self) -> usize { self.installed.load(Ordering::Relaxed) }
    pub fn list_lines(&self) -> [usize;3] {
        [EASYLIST.lines().count(), EASYPRIVACY.lines().count(), ANNOYANCES.lines().count()]
    }
    pub fn popup_handler(&self) -> impl Fn(String) -> bool + Send + Sync + 'static {
        let cfg = self.cfg.clone();
        let count = self.count.clone();
        move |target| {
            let settings = cfg.read().unwrap_or_else(|e| e.into_inner());
            if settings.enabled && settings.popups && !matches_domain(&domains_from(&settings.allowlist), &target) {
                count.fetch_add(1, Ordering::Relaxed);
                false
            } else { true }
        }
    }
    pub fn install(&self, view: &WebView) -> windows::core::Result<()> {
        unsafe {
            let core = view.controller().CoreWebView2()?;
            let env = core.cast::<ICoreWebView2_2>()?.Environment()?;
            core.AddWebResourceRequestedFilter(w!("http://*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
            core.AddWebResourceRequestedFilter(w!("https://*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
            let state = self.clone();
            let mut token = Default::default();
            let handler = WebResourceRequestedEventHandler::create(Box::new(move |sender, args| {
                let Some(args) = args else { return Ok(()); };
                state.requests.fetch_add(1, Ordering::Relaxed);
                let result: windows::core::Result<()> = (|| {
                    let request = args.Request()?;
                    let mut raw = PWSTR::null();
                    request.Uri(&mut raw)?;
                    let address = take_pwstr(raw);
                    let mut source = address.clone();
                    if let Some(core) = sender {
                        let mut raw_source = PWSTR::null();
                        if core.Source(&mut raw_source).is_ok() {
                            let value = take_pwstr(raw_source);
                            if crate::settings::valid_url(&value) { source = value; }
                        }
                    }
                    let cfg = state.cfg.read().unwrap_or_else(|e| e.into_inner());
                    if !active_for(&cfg, &source) || matches_domain(&domains_from(&cfg.allowlist), &address) { return Ok(()); }
                    drop(cfg);
                    let mut context = COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL;
                    args.ResourceContext(&mut context)?;
                    let mut raw_method = PWSTR::null();
                    request.Method(&mut raw_method)?;
                    let method = take_pwstr(raw_method);
                    let request = Request::new(&address, &source, request_kind(context), &method);
                    if let Ok(request) = request {
                        // adblock 0.13.9: should_block() evaluates rule priority and exceptions.
                        if state.rules.borrow().check_network_request(&request).should_block() {
                            // A synthetic response prevents the actual transfer.
                            let response = env.CreateWebResourceResponse(None::<&IStream>, 403, w!("Blocked"), w!("Content-Length: 0\r\nCache-Control: no-store"))?;
                            args.SetResponse(&response)?;
                            state.count.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                    Ok(())
                })();
                if result.is_err() { state.errors.fetch_add(1, Ordering::Relaxed); }
                result
            }));
            core.add_WebResourceRequested(&handler, &mut token)?;
            let mut permission_token = Default::default();
            let cfg = self.cfg.clone();
            let permission_handler = PermissionRequestedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut kind = COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS;
                    args.PermissionKind(&mut kind)?;
                    if kind == COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS && cfg.read().unwrap_or_else(|e| e.into_inner()).notifications {
                        args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?;
                    }
                }
                Ok(())
            }));
            core.add_PermissionRequested(&permission_handler, &mut permission_token)?;
            self.installed.fetch_add(1, Ordering::Relaxed);
        }
        Ok(())
    }
    pub fn cosmetic(&self, view: &WebView, address: &str, classes: &[String], ids: &[String]) {
        let settings = self.cfg.read().unwrap_or_else(|e| e.into_inner());
        if !(settings.cosmetic && active_for(&settings, address)) {
            let _ = view.evaluate_script("document.getElementById('tecnicom-ad-style')?.remove()");
            return;
        }
        let engine = self.rules.borrow();
        let resources = engine.url_cosmetic_resources(address);
        let mut selectors: HashSet<String> = resources.hide_selectors;
        if !resources.generichide {
            selectors.extend(engine.hidden_class_id_selectors(classes.iter(), ids.iter(), &resources.exceptions));
        }
        let mut css = String::new();
        if settings.ads && !resources.generichide { css.push_str(BASIC_CSS); css.push('\n'); }
        let mut sorted = selectors.into_iter().collect::<Vec<_>>();
        sorted.sort();
        for selector in sorted.into_iter().take(5000) {
            // Only CSS rules; do not execute scriptlets or procedural actions.
            if selector.len() <= 2048 && !selector.chars().any(|c| matches!(c, '{' | '}' | ';')) {
                css.push_str(&selector); css.push_str("{display:none!important;}\n");
            }
        }
        if let Ok(json) = serde_json::to_string(&css) {
            let js = format!("(function(css){{if(!document.documentElement)return;let s=document.getElementById('tecnicom-ad-style');if(!s){{s=document.createElement('style');s.id='tecnicom-ad-style';(document.head||document.documentElement).appendChild(s);}}if(s.textContent!==css)s.textContent=css;}})({json})");
            let _ = view.evaluate_script(&js);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn domain_boundaries() {
        let d = domains_from("doubleclick.net\n# comment\n tracker.example\n");
        assert!(matches_domain(&d, "https://a.doubleclick.net/ad"));
        assert!(!matches_domain(&d, "https://notdoubleclick.net/"));
    }
    #[test] fn engine_actually_matches_rule() {
        let mut cfg = Settings::default();
        cfg.ads = false; cfg.trackers = false; cfg.annoyances = false;
        cfg.custom_domains = "ad.example".into();
        let engine = compile(&cfg);
        let blocked = Request::new("https://sub.ad.example/banner.js","https://site.example/","script","GET").unwrap();
        let allowed = Request::new("https://notad.example/banner.js","https://site.example/","script","GET").unwrap();
        assert!(engine.check_network_request(&blocked).should_block());
        assert!(!engine.check_network_request(&allowed).should_block());
    }
    #[test] fn engine_respects_exceptions_and_important_rules() {
        let mut filters = FilterSet::new(false);
        filters.add_filter_list(
            "||ads.example^\n@@||ads.example/allowed.js\n||ads.example/force.js$important\n@@||ads.example/force.js".to_owned(),
            Default::default(),
        );
        let engine = Engine::new_with_filter_set(filters);
        let request = |path: &str| Request::new(
            &format!("https://ads.example/{path}"), "https://site.example/",
            "script", "GET",
        ).unwrap();
        assert!(engine.check_network_request(&request("banner.js")).should_block());
        assert!(!engine.check_network_request(&request("allowed.js")).should_block());
        assert!(engine.check_network_request(&request("force.js")).should_block());
    }
    #[test] fn protection_can_be_disabled_and_allowlisted() {
        let mut cfg = Settings::default();
        cfg.allowlist = "trusted.example".to_owned();
        assert!(active_for(&cfg, "https://other.example/"));
        assert!(!active_for(&cfg, "https://sub.trusted.example/"));
        assert!(active_for(&cfg, "https://nottrusted.example/"));
        cfg.enabled = false;
        assert!(!active_for(&cfg, "https://other.example/"));
    }
}

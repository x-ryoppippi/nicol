use crate::config::{self, APP_BUNDLE_ID, BrowserEntry, Config, ModifierKey};
use crate::router::{self, RouteDecision};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate, NSEvent, NSEventModifierFlags,
    NSMenu, NSMenuItem, NSPasteboard, NSPasteboardTypeString, NSWorkspace, NSWorkspaceOpenConfiguration,
};
use objc2_foundation::{
    NSArray, NSBundle, NSNotification, NSObject, NSObjectProtocol, NSPoint, NSSize, NSString, NSTimer, NSURL,
};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::Path;

const COPY_URL_TAG: isize = -100;

/// Discover installed apps registered to open https:// URLs (excluding Linkmux itself).
pub fn discover_browsers() -> Vec<(String, String)> {
    let ws = NSWorkspace::sharedWorkspace();
    let probe = NSString::from_str("https://example.com");
    let Some(probe_url) = NSURL::URLWithString(&probe) else {
        return Vec::new();
    };
    let app_urls = ws.URLsForApplicationsToOpenURL(&probe_url);
    let mut seen = HashSet::new();
    let mut results = Vec::new();

    for i in 0..app_urls.count() {
        let app_url = app_urls.objectAtIndex(i);
        let Some(path_ns) = app_url.path() else {
            continue;
        };
        let path_str = path_ns.to_string();
        let Some(bundle) = NSBundle::bundleWithPath(&path_ns) else {
            continue;
        };
        let Some(bid_ns) = bundle.bundleIdentifier() else {
            continue;
        };
        let bid = bid_ns.to_string();
        if bid == APP_BUNDLE_ID || !seen.insert(bid.clone()) {
            continue;
        }
        let name = Path::new(&path_str)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(&bid)
            .to_string();
        results.push((name, bid));
    }

    results.sort_by_key(|a| a.0.to_lowercase());
    results
}

fn resolve_app_url(target: &str) -> Option<Retained<NSURL>> {
    if target.starts_with('/') {
        let ns = NSString::from_str(target);
        return Some(NSURL::fileURLWithPath(&ns));
    }
    let ws = NSWorkspace::sharedWorkspace();
    let ns_bid = NSString::from_str(target);
    ws.URLForApplicationWithBundleIdentifier(&ns_bid)
}

pub fn open_url_in_browser(url_str: &str, target: &str) -> Result<(), String> {
    let ns_url_str = NSString::from_str(url_str);
    let url = NSURL::URLWithString(&ns_url_str).ok_or_else(|| format!("Invalid URL: {url_str}"))?;
    let app_url = resolve_app_url(target).ok_or_else(|| format!("Application not found: {target}"))?;

    let ws = NSWorkspace::sharedWorkspace();
    let urls = NSArray::from_retained_slice(&[url]);
    let cfg = NSWorkspaceOpenConfiguration::configuration();
    ws.openURLs_withApplicationAtURL_configuration_completionHandler(&urls, &app_url, &cfg, None);
    Ok(())
}

fn copy_to_clipboard(text: &str) {
    let pb = NSPasteboard::generalPasteboard();
    pb.clearContents();
    let ns = NSString::from_str(text);
    unsafe {
        pb.setString_forType(&ns, NSPasteboardTypeString);
    }
}

fn frontmost_app_bundle_id() -> Option<String> {
    let ws = NSWorkspace::sharedWorkspace();
    let app = ws.frontmostApplication()?;
    let bid = app.bundleIdentifier()?.to_string();
    if bid == APP_BUNDLE_ID { None } else { Some(bid) }
}

fn is_modifier_pressed(modifier: ModifierKey) -> bool {
    let flags = NSEvent::modifierFlags_class();
    match modifier {
        ModifierKey::Option => flags.contains(NSEventModifierFlags::Option),
        ModifierKey::Command => flags.contains(NSEventModifierFlags::Command),
        ModifierKey::Shift => flags.contains(NSEventModifierFlags::Shift),
        ModifierKey::Control => flags.contains(NSEventModifierFlags::Control),
        ModifierKey::None => false,
    }
}

fn picker_browsers(cfg: &Config) -> Vec<BrowserEntry> {
    if !cfg.browsers.is_empty() {
        return cfg.browsers.clone();
    }
    discover_browsers()
        .into_iter()
        .map(|(name, bundle_id)| BrowserEntry { name, bundle_id })
        .collect()
}

struct MenuTargetIvars {
    selected_tag: Cell<Option<isize>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = MenuTargetIvars]
    struct MenuTarget;

    unsafe impl NSObjectProtocol for MenuTarget {}

    impl MenuTarget {
        #[unsafe(method(pickItem:))]
        fn pick_item(&self, sender: &NSMenuItem) {
            self.ivars().selected_tag.set(Some(sender.tag()));
        }
    }
);

impl MenuTarget {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(MenuTargetIvars {
            selected_tag: Cell::new(None),
        });
        unsafe { msg_send![super(this), init] }
    }
}

/// Show a native NSMenu browser picker at the current cursor location.
pub fn show_picker(mtm: MainThreadMarker, cfg: &Config, url_str: &str) {
    let browsers = picker_browsers(cfg);
    if browsers.is_empty() {
        let _ = open_url_in_browser(url_str, &cfg.default_browser);
        return;
    }

    let menu = NSMenu::new(mtm);
    let target = MenuTarget::new(mtm);
    let ws = NSWorkspace::sharedWorkspace();

    // Header showing truncated URL (disabled)
    let preview: String = if url_str.chars().count() > 54 {
        let mut s: String = url_str.chars().take(54).collect();
        s.push('…');
        s
    } else {
        url_str.to_string()
    };
    let header_title = NSString::from_str(&preview);
    let empty = NSString::from_str("");
    let header = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &header_title, None, &empty)
    };
    header.setEnabled(false);
    menu.addItem(&header);
    menu.addItem(&NSMenuItem::separatorItem(mtm));

    for (idx, b) in browsers.iter().enumerate() {
        let title = NSString::from_str(&b.name);
        let key_str = if idx < 9 {
            (idx + 1).to_string()
        } else {
            String::new()
        };
        let key = NSString::from_str(&key_str);
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &title,
                Some(sel!(pickItem:)),
                &key,
            )
        };
        item.setKeyEquivalentModifierMask(NSEventModifierFlags::empty());
        item.setTag(idx as isize);
        unsafe {
            item.setTarget(Some(&target));
        }

        if let Some(app_url) = resolve_app_url(&b.bundle_id)
            && let Some(path) = app_url.path()
        {
            let icon = ws.iconForFile(&path);
            icon.setSize(NSSize::new(16.0, 16.0));
            item.setImage(Some(&icon));
        }
        menu.addItem(&item);
    }

    menu.addItem(&NSMenuItem::separatorItem(mtm));

    let copy_title = NSString::from_str("Copy URL");
    let copy_key = NSString::from_str("c");
    let copy_item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &copy_title,
            Some(sel!(pickItem:)),
            &copy_key,
        )
    };
    copy_item.setKeyEquivalentModifierMask(NSEventModifierFlags::empty());
    copy_item.setTag(COPY_URL_TAG);
    unsafe {
        copy_item.setTarget(Some(&target));
    }
    menu.addItem(&copy_item);

    let loc: NSPoint = NSEvent::mouseLocation();
    let app = NSApplication::sharedApplication(mtm);
    #[allow(deprecated)]
    app.activateIgnoringOtherApps(true);

    menu.popUpMenuPositioningItem_atLocation_inView(None, loc, None);

    if let Some(tag) = target.ivars().selected_tag.get() {
        if tag == COPY_URL_TAG {
            copy_to_clipboard(url_str);
        } else if let Some(chosen) = browsers.get(tag as usize)
            && let Err(e) = open_url_in_browser(url_str, &chosen.bundle_id)
        {
            eprintln!("linkmux: {e}");
        }
    }
}

pub fn handle_single_url(
    mtm: MainThreadMarker,
    cfg: &Config,
    raw_url: &str,
    source_app: Option<&str>,
    force_picker: bool,
) {
    let res = router::route(cfg, raw_url, source_app, force_picker);
    match res.decision {
        RouteDecision::ShowPicker => show_picker(mtm, cfg, &res.url),
        RouteDecision::OpenIn(browser) => {
            if let Err(e) = open_url_in_browser(&res.url, &browser) {
                eprintln!("linkmux: {e}");
                // Fallback to picker if configured browser isn't installed
                show_picker(mtm, cfg, &res.url);
            }
        }
    }
}

struct DelegateIvars {
    idle_timer: RefCell<Option<Retained<NSTimer>>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = DelegateIvars]
    struct AppDelegate;

    unsafe impl NSObjectProtocol for AppDelegate {}

    unsafe impl NSApplicationDelegate for AppDelegate {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn did_finish_launching(&self, _notification: &NSNotification) {
            let cfg = config::load_config().unwrap_or_default();
            self.reset_idle_timer(cfg.idle_exit_seconds);
        }

        #[unsafe(method(application:openURLs:))]
        fn open_urls(&self, _application: &NSApplication, urls: &NSArray<NSURL>) {
            let mtm = self.mtm();
            let cfg = config::load_config().unwrap_or_else(|e| {
                eprintln!("linkmux: {e}");
                Config::default()
            });
            let source_app = frontmost_app_bundle_id();
            let force_picker = is_modifier_pressed(cfg.picker_modifier);

            // Cancel idle timer while handling URLs (especially while picker is open)
            self.cancel_idle_timer();

            for i in 0..urls.count() {
                let url = urls.objectAtIndex(i);
                if let Some(s) = url.absoluteString() {
                    handle_single_url(
                        mtm,
                        &cfg,
                        &s.to_string(),
                        source_app.as_deref(),
                        force_picker,
                    );
                }
            }

            self.reset_idle_timer(cfg.idle_exit_seconds);
        }
    }

    impl AppDelegate {
        #[unsafe(method(onIdleTimeout:))]
        fn on_idle_timeout(&self, _timer: &NSTimer) {
            let app = NSApplication::sharedApplication(self.mtm());
            app.terminate(None);
        }
    }
);

impl AppDelegate {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(DelegateIvars {
            idle_timer: RefCell::new(None),
        });
        unsafe { msg_send![super(this), init] }
    }

    fn cancel_idle_timer(&self) {
        if let Some(timer) = self.ivars().idle_timer.borrow_mut().take() {
            timer.invalidate();
        }
    }

    fn reset_idle_timer(&self, seconds: u64) {
        self.cancel_idle_timer();
        if seconds == 0 {
            return;
        }
        let target: &AnyObject = self.as_ref();
        let timer = unsafe {
            NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                seconds as f64,
                target,
                sel!(onIdleTimeout:),
                None,
                false,
            )
        };
        *self.ivars().idle_timer.borrow_mut() = Some(timer);
    }
}

/// Run as a background AppKit URL handler (.app bundle entry point).
pub fn run_app() {
    let mtm = MainThreadMarker::new().expect("must run on main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);

    let delegate = AppDelegate::new(mtm);
    app.setDelegate(Some(objc2::runtime::ProtocolObject::from_ref(&*delegate)));
    app.run();
}

/// Run a one-shot CLI open (optionally showing the native picker).
pub fn run_cli_open(raw_url: &str, force_picker: bool) {
    let mtm = MainThreadMarker::new().expect("must run on main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);

    let cfg = config::load_config().unwrap_or_else(|e| {
        eprintln!("linkmux: {e}");
        Config::default()
    });
    let source_app = frontmost_app_bundle_id();
    handle_single_url(mtm, &cfg, raw_url, source_app.as_deref(), force_picker);
}

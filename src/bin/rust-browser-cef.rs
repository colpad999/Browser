//! Experimental CEF desktop window.
//!
//! Build with: cargo build --features cef-runtime --bin rust-browser-cef
//! This is a minimal web-content window. Address-bar controls and the live
//! adblock callback are separate follow-up integrations.
use cef::*;
use std::cell::RefCell;

wrap_client! {
    struct RustBrowserClient;
    impl Client {}
}

wrap_browser_view_delegate! {
    struct RustBrowserViewDelegate;

    impl ViewDelegate {}

    impl BrowserViewDelegate {
        fn browser_runtime_style(&self) -> RuntimeStyle {
            RuntimeStyle::DEFAULT
        }
    }
}

wrap_window_delegate! {
    struct RustBrowserWindowDelegate {
        browser_view: RefCell<Option<BrowserView>>,
    }

    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size { width: 1120, height: 760 }
        }
    }

    impl PanelDelegate {}

    impl WindowDelegate {
        fn on_window_created(&self, window: Option<&mut Window>) {
            let browser_view = self.browser_view.borrow();
            let (Some(window), Some(browser_view)) = (window, browser_view.as_ref()) else {
                return;
            };
            let mut view = View::from(browser_view);
            window.add_child_view(Some(&mut view));
            window.show();
        }

        fn on_window_destroyed(&self, _window: Option<&mut Window>) {
            *self.browser_view.borrow_mut() = None;
        }

        fn window_runtime_style(&self) -> RuntimeStyle {
            RuntimeStyle::DEFAULT
        }
    }
}

wrap_app! {
    struct RustBrowserApp;

    impl App {
        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            Some(RustBrowserProcessHandler::new(RefCell::new(None)))
        }
    }
}

wrap_browser_process_handler! {
    struct RustBrowserProcessHandler {
        client: RefCell<Option<Client>>,
    }

    impl BrowserProcessHandler {
        fn on_context_initialized(&self) {
            debug_assert_ne!(currently_on(ThreadId::UI), 0);

            let client = RustBrowserClient::new();
            *self.client.borrow_mut() = Some(client);

            let command_line = command_line_get_global().expect("CEF command line unavailable");
            let requested_url = CefString::from(
                &command_line.switch_value(Some(&CefString::from("url")))
            ).to_string();
            let initial_url = if requested_url.is_empty() {
                "https://example.com/".to_string()
            } else {
                requested_url
            };

            let url = CefString::from(initial_url.as_str());
            let settings = BrowserSettings::default();
            let mut client = self.client.borrow_mut();
            let mut view_delegate = RustBrowserViewDelegate::new();
            let browser_view = browser_view_create(
                client.as_mut(),
                Some(&url),
                Some(&settings),
                None,
                None,
                Some(&mut view_delegate),
            );

            let mut window_delegate =
                RustBrowserWindowDelegate::new(RefCell::new(browser_view));
            window_create_top_level(Some(&mut window_delegate));
        }
    }
}

fn main() {
    // Initialize the CEF API table before calling the generated bindings.
    let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);

    let args = cef::args::Args::new();
    let command_line = args.as_cmd_line().expect("failed to parse command line");
    let main_args = args.as_main_args();

    // CEF launches this same executable for renderer/GPU/utility subprocesses.
    let process_type = CefString::from("type");
    let is_subprocess = command_line.has_switch(Some(&process_type)) != 0;
    let process_result = execute_process(Some(main_args), None, std::ptr::null_mut());
    if is_subprocess {
        if process_result < 0 {
            eprintln!("CEF subprocess failed to initialize");
        }
        return;
    }
    if process_result != -1 {
        eprintln!("Unexpected CEF browser-process result: {process_result}");
        return;
    }

    let mut app = RustBrowserApp::new();
    // Development bootstrap only. Production packaging must enable and install
    // the CEF sandbox helper instead of disabling the sandbox.
    let settings = Settings {
        no_sandbox: 1,
        ..Default::default()
    };
    let initialized = initialize(
        Some(main_args),
        Some(&settings),
        Some(&mut app),
        std::ptr::null_mut(),
    );
    if initialized != 1 {
        eprintln!("CEF initialization failed: {initialized}");
        return;
    }

    run_message_loop();
    shutdown();
}

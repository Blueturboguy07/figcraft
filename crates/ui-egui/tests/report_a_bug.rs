//! Help > Report a Bug. A test binary of its own: the page is one switch for the whole process.

use figcraft_engine::Session;
use figcraft_engine::catalog::MENU;
use figcraft_ui_egui::{FigApp, NoServices, menus};

#[test]
fn the_help_menu_opens_report_a_bug() {
    assert!(MENU.iter().any(|m| m.menu == "Help" && m.label == "Report a Bug" && m.id == "help.reportBug"));
    let mut app = FigApp::new(Session::new(), Box::new(NoServices));
    menus::invoke(&mut app, "help.reportBug");
    assert!(craft_publik::report::is_open());
}

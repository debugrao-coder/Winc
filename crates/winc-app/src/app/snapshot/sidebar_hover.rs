//! 侧栏自动隐藏的测试。
//!
//! 自动隐藏开启时侧栏默认收起，鼠标进入编辑区左侧的热区才浮在正文之上滑出，移开后延后收回；
//! 把焦点放进侧栏的命令则把它钉住。测试底座默认关掉自动隐藏（既有用例按侧栏常驻写的），
//! 这一组在打开目录之前显式打开。

use super::*;

/// 热区内的横坐标：编辑区左边缘之后 8–24 逻辑像素（避开窗口的缩放边框）。
const HOT: f32 = 20.0;

fn autohide_app(path: &Path, dark: bool) -> App {
    let mut app = blank_app(dark);
    app.pointer.cursor_inside = true;
    app.panels.sidebar.hover_reveal_off = false;
    if !path.is_dir()
        && let Some(parent) = path.parent()
    {
        app.open_path(parent);
    }
    app.open_path(path);
    app
}

#[test]
fn hovering_the_editor_left_band_slides_the_sidebar_over_the_body() {
    let dir = sample_folder("sidebar-hover-reveal");
    let mut app = autohide_app(&dir.join("short.rs"), false);
    paint(&mut app);
    assert!(!app.sidebar_open(), "自动隐藏开启时打开目录默认收起");
    let editor_x = app.layout.editor.x;

    // 鼠标进入热区：侧栏滑出并浮在编辑区之上，编辑区左边缘不动，正文不重排。
    app.on_mouse_move(HOT, 400.0);
    paint(&mut app);
    assert!(app.panels.sidebar.hover_reveal);
    assert!(app.sidebar_interactive());
    assert_eq!(app.layout.sidebar.x, crate::theme::ISLAND_MARGIN);
    assert_eq!(app.layout.editor.x, editor_x);

    // 窗口的缩放边框那一段不触发：去左边缘调窗口大小时侧栏不会滑出来。
    app.on_mouse_move(2.0, 400.0);
    paint(&mut app);
    assert!(
        app.panels.sidebar.hover_reveal,
        "已滑出时停在缩放边框上不收回"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_sidebar_waits_before_retracting_and_cancels_if_the_pointer_returns() {
    let dir = sample_folder("sidebar-hover-delay");
    let mut app = autohide_app(&dir.join("short.rs"), false);
    paint(&mut app);

    app.on_mouse_move(HOT, 400.0);
    paint(&mut app);
    assert!(app.panels.sidebar.hover_reveal);

    // 鼠标移出：记下收回期限，不立刻收。
    app.on_mouse_move(900.0, 400.0);
    let until = app
        .panels
        .sidebar
        .hover_release_at
        .expect("移出后应记下收回期限");
    assert!(app.panels.sidebar.hover_reveal, "期限内仍保持滑出");
    assert_eq!(
        app.sidebar_hover_tick(until - Duration::from_millis(1)),
        Some(until)
    );
    assert!(app.panels.sidebar.hover_reveal, "没到期不收回");

    // 期限内鼠标回到侧栏：取消收回。
    app.on_mouse_move(HOT, 400.0);
    assert!(app.panels.sidebar.hover_release_at.is_none());
    assert!(app.panels.sidebar.hover_reveal);

    // 再次移出并等到期：收回。
    app.on_mouse_move(900.0, 400.0);
    let until = app
        .panels
        .sidebar
        .hover_release_at
        .expect("再次移出应记下期限");
    assert_eq!(app.sidebar_hover_tick(until), None);
    assert!(!app.panels.sidebar.hover_reveal);
    assert!(app.layout.sidebar.right() <= 0.0);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_pinned_sidebar_is_not_affected_by_hover_reveal() {
    let dir = sample_folder("sidebar-hover-pinned");
    let mut app = autohide_app(&dir.join("short.rs"), false);
    app.set_sidebar(true);
    paint(&mut app);
    assert!(app.sidebar_open());

    // 钉住时鼠标经过热区不触发滑出，侧栏继续挤压编辑区。
    app.on_mouse_move(HOT, 400.0);
    paint(&mut app);
    assert!(!app.panels.sidebar.hover_reveal);
    assert!(app.layout.editor.x > app.layout.sidebar.right());

    // 取消钉住之后悬停滑出才重新生效。
    app.set_sidebar(false);
    app.on_mouse_move(HOT, 400.0);
    paint(&mut app);
    assert!(app.panels.sidebar.hover_reveal);

    // 光标离开窗口时立刻收起，不留在滑出状态。
    app.cursor_left();
    paint(&mut app);
    assert!(!app.panels.sidebar.hover_reveal);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn focusing_the_sidebar_pins_it() {
    let dir = sample_folder("sidebar-focus-pins");
    let mut app = autohide_app(&dir.join("short.rs"), false);
    paint(&mut app);
    assert!(!app.sidebar_open());

    // 把焦点放进侧栏的命令钉住侧栏：临时滑出的侧栏随时会收走，没法在里面打字。
    app.run_action(crate::keymap::Action::FocusSidebar);
    paint(&mut app);
    assert!(app.sidebar_open());
    assert!(!app.panels.sidebar.hover_reveal);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_hovered_sidebar_hides_its_view_switch_icons() {
    let dir = sample_folder("sidebar-hover-tabs");
    let mut app = autohide_app(&dir.join("short.rs"), false);
    paint(&mut app);

    // 滑出时顶栏那条归标签页：视图切换图标按固定显示的位置算，滑出时会压在标签文字上。
    app.on_mouse_move(HOT, 400.0);
    paint(&mut app);
    assert!(app.panels.sidebar.hover_reveal);
    assert!(app.pinned_sidebar_tabs().is_empty());

    // 钉住之后这一排回来。
    app.set_sidebar(true);
    paint(&mut app);
    assert!(!app.pinned_sidebar_tabs().is_empty());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn turning_auto_hide_off_restores_the_always_open_sidebar() {
    let dir = sample_folder("sidebar-autohide-off");
    let mut app = autohide_app(&dir.join("short.rs"), false);
    paint(&mut app);
    assert!(!app.sidebar_open(), "自动隐藏开启时默认收起");

    app.on_mouse_move(HOT, 400.0);
    paint(&mut app);
    assert!(app.panels.sidebar.hover_reveal);

    // 关掉自动隐藏：侧栏常驻，悬停滑出停用。
    app.settings_toggle(crate::layout::Setting::SidebarAutoHide);
    paint(&mut app);
    assert!(app.sidebar_open());
    assert!(!app.panels.sidebar.hover_reveal);

    // 收起后热区不再触发滑出。
    app.set_sidebar(false);
    app.on_mouse_move(HOT, 400.0);
    paint(&mut app);
    assert!(!app.panels.sidebar.hover_reveal);
    assert!(app.layout.sidebar.right() <= 0.0);

    let _ = std::fs::remove_dir_all(&dir);
}

/// 浮层侧栏必须盖住它下面的正文：它自己铺底色，否则文件树的文字直接画在正文文字上。
///
/// 两种底色在 Winc 里是同一个颜色，所以不能靠颜色区分；改为比对悬停滑出和固定显示两种状态下
/// 侧栏正文那一块是否逐像素相同——固定显示时底色由 `frame.base()` 铺好，滑出时必须自己铺。
#[cfg(unix)]
#[test]
fn the_hovered_sidebar_covers_the_body_underneath_it() {
    let dir = sample_folder("sidebar-hover-covers");
    let mut app = autohide_app(&dir.join("short.rs"), false);
    paint(&mut app);

    // 固定显示：鼠标停在热区那一行上，两种状态下的悬停目标相同。
    app.set_sidebar(true);
    app.on_mouse_move(HOT, 400.0);
    paint(&mut app);
    assert!(app.sidebar_open());
    let (width, pinned) = {
        let image = app.frame.renderer.as_ref().unwrap().snapshot().unwrap();
        (image.width as usize, image.pixels.clone())
    };

    // 取消固定后鼠标仍在热区：侧栏滑出，浮在正文之上。
    app.set_sidebar(false);
    app.on_mouse_move(HOT, 400.0);
    paint(&mut app);
    assert!(app.panels.sidebar.hover_reveal);
    let hovered = app
        .frame
        .renderer
        .as_ref()
        .unwrap()
        .snapshot()
        .unwrap()
        .pixels
        .clone();

    // 顶栏那条归标签页，从 `TOP_BAR_END` 往下才是侧栏正文。
    let sidebar = app.layout.sidebar;
    let rows = (crate::theme::TOP_BAR_END * SCALE) as usize..(sidebar.bottom() * SCALE) as usize;
    let cols = (sidebar.x * SCALE) as usize..(sidebar.right() * SCALE) as usize;
    let mut differing = 0;
    for row in rows {
        for col in cols.clone() {
            if pinned[row * width + col] != hovered[row * width + col] {
                differing += 1;
            }
        }
    }
    assert_eq!(
        differing, 0,
        "滑出的侧栏有 {differing} 个像素与固定显示时不同"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

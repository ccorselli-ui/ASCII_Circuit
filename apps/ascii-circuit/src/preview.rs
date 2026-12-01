//! Renders the real interface offscreen (no window) and saves pictures to web/.
//! Run with: cargo test --release preview -- --ignored
//! The pictures are used as the fallback preview when a browser has no WebGL.
//! The English screenshots for the README go to docs/images/:
//! cargo test --release readme_screenshots -- --ignored

use crate::app::{AsciiCircuitApp, SymRef, Tool};
use egui::{pos2, vec2};
use egui_kittest::Harness;

fn shot(name: &str, size: (f32, f32), setup: impl FnOnce(&mut AsciiCircuitApp), pointer: Option<(f32, f32)>) {
    let dir = format!("{}/web", env!("CARGO_MANIFEST_DIR"));
    shot_to(&dir, name, size, setup, pointer);
}

fn shot_to(dir: &str, name: &str, size: (f32, f32), setup: impl FnOnce(&mut AsciiCircuitApp), pointer: Option<(f32, f32)>) {
    let mut h = Harness::builder()
        .with_size(vec2(size.0, size.1))
        .with_pixels_per_point(1.0)
        .wgpu()
        .build_eframe(|cc| AsciiCircuitApp::new(cc));
    setup(h.state_mut());
    h.run_steps(4);
    if let Some((x, y)) = pointer {
        h.hover_at(pos2(x, y));
    }
    h.run_steps(4);
    let img = h.render().expect("offscreen rendering failed");
    let path = format!("{dir}/{name}.png");
    img.save(&path).expect("could not save picture");
    println!("saved {path}");
}

fn find(app: &AsciiCircuitApp, id: &str) -> SymRef {
    SymRef::Builtin(app.builtin.iter().position(|s| s.id == id).unwrap_or(0))
}

#[test]
#[ignore]
fn preview() {
    shot("preview-1440", (1440.0, 900.0), |a| a.set_tool(Tool::Wire), Some((980.0, 560.0)));
    shot(
        "preview-component",
        (1440.0, 900.0),
        |a| {
            a.set_tool(Tool::Component);
            a.symbol = find(a, "opamp");
        },
        Some((1000.0, 330.0)),
    );
    shot(
        "preview-light",
        (1440.0, 900.0),
        |a| {
            a.settings.dark = false;
            a.set_tool(Tool::Select);
            a.selection = Some(crate::grid::CellRect { x0: 8, y0: 3, x1: 30, y1: 12 });
            a.settings.unicode_lines = true;
        },
        None,
    );
    shot(
        "preview-unicode",
        (1440.0, 900.0),
        |a| {
            a.settings.unicode_lines = true;
            a.modal = crate::app::Modal::Ascii;
        },
        None,
    );
    shot(
        "preview-logic",
        (1440.0, 900.0),
        |a| {
            a.set_tool(Tool::Component);
            a.symbol = find(a, "nand");
            a.search = "(".into();
        },
        Some((1000.0, 330.0)),
    );
    shot("preview-768", (768.0, 900.0), |a| a.set_tool(Tool::Wire), None);
    shot("preview-390", (390.0, 900.0), |a| a.set_tool(Tool::Wire), Some((200.0, 400.0)));
    shot(
        "preview-390-drawer",
        (390.0, 900.0),
        |a| {
            a.layout_tier = 2;
            a.drawer_left = true;
        },
        None,
    );
}

/// English screenshots for the README (docs/images/).
#[test]
#[ignore]
fn readme_screenshots() {
    let dir = format!("{}/../../docs/images", env!("CARGO_MANIFEST_DIR"));
    std::fs::create_dir_all(&dir).expect("could not create docs/images");
    let en = |a: &mut AsciiCircuitApp| a.settings.german = false;
    shot_to(&dir, "main-dark", (1440.0, 900.0), |a| {
        en(a);
        a.settings.dark = true;
        a.set_tool(Tool::Wire);
    }, Some((980.0, 560.0)));
    shot_to(&dir, "main-light", (1440.0, 900.0), |a| {
        en(a);
        a.settings.dark = false;
        a.set_tool(Tool::Select);
        a.selection = Some(crate::grid::CellRect { x0: 8, y0: 3, x1: 30, y1: 12 });
    }, None);
    shot_to(&dir, "component-opamp", (1440.0, 900.0), |a| {
        en(a);
        a.settings.dark = true;
        a.set_tool(Tool::Component);
        a.symbol = find(a, "opamp");
    }, Some((1000.0, 330.0)));
    shot_to(&dir, "logic-gates", (1440.0, 900.0), |a| {
        en(a);
        a.settings.dark = true;
        a.set_tool(Tool::Component);
        a.symbol = find(a, "nand");
        a.search = "(".into();
    }, Some((1000.0, 330.0)));
    shot_to(&dir, "unicode-export", (1440.0, 900.0), |a| {
        en(a);
        a.settings.dark = true;
        a.settings.unicode_lines = true;
        a.modal = crate::app::Modal::Ascii;
    }, None);
    shot_to(&dir, "mobile", (390.0, 844.0), |a| {
        en(a);
        a.settings.dark = true;
        a.set_tool(Tool::Wire);
    }, None);
    shot_to(&dir, "mobile-drawer", (390.0, 844.0), |a| {
        en(a);
        a.settings.dark = true;
        a.layout_tier = 2;
        a.drawer_left = true;
    }, None);
}

/// Drives the real interface with pointer and key events, like a person would.
#[test]
fn draw_wire_place_component_and_undo() {
    use egui::{Event, PointerButton};
    let mut h = Harness::builder().with_size(vec2(1440.0, 900.0)).build_eframe(|cc| AsciiCircuitApp::new(cc));
    h.state_mut().grid.clear();
    h.state_mut().set_tool(Tool::Wire);
    h.run_steps(3);

    let press = |h: &mut Harness<AsciiCircuitApp>, x: f32, y: f32, pressed: bool| {
        h.event(Event::PointerButton { pos: pos2(x, y), button: PointerButton::Primary, pressed, modifiers: Default::default() });
        h.step();
    };
    let mv = |h: &mut Harness<AsciiCircuitApp>, x: f32, y: f32| {
        h.event(Event::PointerMoved(pos2(x, y)));
        h.step();
    };

    // Drag a wire across the canvas: right, then down.
    mv(&mut h, 500.0, 300.0);
    press(&mut h, 500.0, 300.0, true);
    for i in 1..=10 {
        mv(&mut h, 500.0 + i as f32 * 20.0, 300.0 + i as f32 * 8.0);
    }
    press(&mut h, 700.0, 380.0, false);
    h.run_steps(2);
    let ascii = h.state().grid.to_ascii();
    assert!(ascii.contains("---"), "no wire drawn:\n{ascii}");
    assert!(ascii.contains('.') && ascii.contains('|'), "wire has no bend:\n{ascii}");

    // Place a resistor with a click.
    h.state_mut().set_tool(Tool::Component);
    mv(&mut h, 900.0, 600.0);
    press(&mut h, 900.0, 600.0, true);
    press(&mut h, 900.0, 600.0, false);
    h.run_steps(2);
    let with_part = h.state().grid.to_ascii();
    assert!(with_part.contains("|___|"), "resistor not placed:\n{with_part}");

    // Undo removes the resistor again.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
    assert_eq!(h.state().grid.to_ascii(), ascii);
    println!("{ascii}");
}

/// Dragging with the middle mouse button moves the view.
#[test]
fn middle_drag_pans_the_view() {
    use egui::{Event, PointerButton};
    let mut h = Harness::builder().with_size(vec2(1000.0, 700.0)).build_eframe(|cc| AsciiCircuitApp::new(cc));
    h.run_steps(3);
    let before = h.state().grid.clone();
    h.event(Event::PointerMoved(pos2(600.0, 400.0)));
    h.step();
    h.event(Event::PointerButton { pos: pos2(600.0, 400.0), button: PointerButton::Middle, pressed: true, modifiers: Default::default() });
    h.step();
    for i in 1..=10 {
        h.event(Event::PointerMoved(pos2(600.0 - i as f32 * 15.0, 400.0 - i as f32 * 10.0)));
        h.step();
    }
    h.event(Event::PointerButton { pos: pos2(450.0, 300.0), button: PointerButton::Middle, pressed: false, modifiers: Default::default() });
    h.run_steps(3);
    let off = h.state().canvas_offset;
    assert!(off.x > 50.0 && off.y > 30.0, "view did not move: {off:?}");
    assert_eq!(h.state().grid, before, "panning must not draw");
}

/// A placed component can be turned later: point at it with the Select tool and press R.
#[test]
fn placed_component_turns_with_r() {
    use egui::{Event, PointerButton};
    let mut h = Harness::builder().with_size(vec2(1440.0, 900.0)).build_eframe(|cc| AsciiCircuitApp::new(cc));
    h.state_mut().grid.clear();
    h.state_mut().set_tool(Tool::Component);
    let npn = find(h.state(), "npn");
    h.state_mut().symbol = npn;
    h.state_mut().symbol_dir = 0;
    h.run_steps(3);
    // Place it.
    h.event(Event::PointerMoved(pos2(800.0, 400.0)));
    h.step();
    h.event(Event::PointerButton { pos: pos2(800.0, 400.0), button: PointerButton::Primary, pressed: true, modifiers: Default::default() });
    h.step();
    h.event(Event::PointerButton { pos: pos2(800.0, 400.0), button: PointerButton::Primary, pressed: false, modifiers: Default::default() });
    h.run_steps(2);
    let placed = h.state().grid.to_ascii();
    let east = h.state().builtin.iter().find(|s| s.id == "npn").unwrap().variants.clone();
    assert_eq!(placed, east[0].to_text(), "not placed as drawn:\n{placed}");

    // Select tool, point at it, R turns it to the next direction (S), Shift+R back.
    h.state_mut().set_tool(Tool::Select);
    h.event(Event::PointerMoved(pos2(800.0, 400.0)));
    h.run_steps(2);
    h.key_press(egui::Key::R);
    h.run_steps(2);
    let turned = h.state().grid.to_ascii();
    assert_eq!(turned, east[1].to_text(), "not turned:\n{turned}");
    assert!(h.state().selection.is_some(), "turned component should be selected");
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::R);
    h.run_steps(2);
    assert_eq!(h.state().grid.to_ascii(), east[0].to_text());

    // Turning a European gate keeps its label readable.
    h.state_mut().grid.clear();
    let and = find(h.state(), "and");
    let gate = h.state().builtin.iter().find(|s| s.id == "and").unwrap().variants.clone();
    h.state_mut().grid.stamp(&gate[0], 40, 10);
    let p = h.state().component_at((43, 12)).expect("gate not recognised");
    assert_eq!(p.sym, and);
    h.state_mut().rotate_component(p, 1);
    assert_eq!(h.state().grid.to_ascii(), gate[1].to_text());
    assert!(h.state().grid.to_ascii().contains('&'));
}

/// Clicking selects what is under the pointer; dragging a component moves it.
#[test]
fn click_selects_and_drag_moves() {
    use crate::grid::{Art, CellRect};
    use egui::{Event, PointerButton};
    let mut h = Harness::builder().with_size(vec2(1440.0, 900.0)).build_eframe(|cc| AsciiCircuitApp::new(cc));
    {
        let a = h.state_mut();
        a.grid.clear();
        let resistor = a.builtin.iter().find(|s| s.id == "resistor").unwrap().variants[0].clone();
        a.grid.stamp(&resistor, 20, 10);
        for x in 40..=45 {
            a.grid.set(x, 20, '-');
        }
        a.grid.stamp(&Art::from_lines(&["10k"]), 60, 5);
        a.set_tool(Tool::Select);
    }
    h.run_steps(3);

    // Find where a cell is on screen: one probe, then whole cells of 9 x 19 px (zoom 100 %).
    let probe = pos2(700.0, 450.0);
    h.event(Event::PointerMoved(probe));
    h.run_steps(2);
    let c0 = h.state().hover.expect("pointer not over the canvas");
    let at = |c: (i32, i32)| pos2(probe.x + (c.0 - c0.0) as f32 * 9.0, probe.y + (c.1 - c0.1) as f32 * 19.0);
    let click = |h: &mut Harness<AsciiCircuitApp>, c: (i32, i32)| {
        let p = at(c);
        h.event(Event::PointerMoved(p));
        h.step();
        h.event(Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: true, modifiers: Default::default() });
        h.step();
        h.event(Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: false, modifiers: Default::default() });
        h.run_steps(2);
    };

    click(&mut h, (23, 11));
    assert_eq!(h.state().selection, Some(CellRect { x0: 20, y0: 10, x1: 26, y1: 11 }), "click on a component");
    click(&mut h, (42, 20));
    assert_eq!(h.state().selection, Some(CellRect { x0: 40, y0: 20, x1: 45, y1: 20 }), "click on a wire");
    click(&mut h, (61, 5));
    assert_eq!(h.state().selection, Some(CellRect { x0: 60, y0: 5, x1: 62, y1: 5 }), "click on a word");
    click(&mut h, (70, 25));
    assert_eq!(h.state().selection, None, "click on empty space");

    // Drag the resistor 5 cells to the right without selecting it first.
    let from = at((23, 11));
    h.event(Event::PointerMoved(from));
    h.step();
    h.event(Event::PointerButton { pos: from, button: PointerButton::Primary, pressed: true, modifiers: Default::default() });
    h.step();
    for i in 1..=5 {
        h.event(Event::PointerMoved(pos2(from.x + i as f32 * 9.0, from.y)));
        h.step();
    }
    let to = pos2(from.x + 45.0, from.y);
    h.event(Event::PointerButton { pos: to, button: PointerButton::Primary, pressed: false, modifiers: Default::default() });
    h.run_steps(3);
    assert!(h.state().floating.is_none());
    assert_eq!(h.state().grid.get(25, 11), '-', "resistor lead should now start at column 25");
    assert_eq!(h.state().grid.get(26, 11), '|');
    assert_eq!(h.state().selection, Some(CellRect { x0: 25, y0: 10, x1: 31, y1: 11 }));
}

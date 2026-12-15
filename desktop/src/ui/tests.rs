//! The interface driven headlessly: presses, drags and keys on the real view, checked against
//! the state they should change.

use rune::{Env, Runtime};

use crate::catalog::catalog;
use crate::model::{Pedal, Rig};
use crate::studio::{Pick, Sheet, State};

/// One view at a time: Rune loads the system's mono font the first time text asks for it, and
/// several runtimes doing that at once on parallel test threads can bring the process down.
static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

struct Window {
    rt: Runtime<State>,
    _turn: std::sync::MutexGuard<'static, ()>,
}
impl std::ops::Deref for Window {
    type Target = Runtime<State>;
    fn deref(&self) -> &Runtime<State> { &self.rt }
}
impl std::ops::DerefMut for Window {
    fn deref_mut(&mut self) -> &mut Runtime<State> { &mut self.rt }
}

fn window(prepare: impl FnOnce(&mut State)) -> Window {
    let turn = ONE_AT_A_TIME.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut s = State::fresh();
    s.started = true;
    prepare(&mut s);
    let mut rt = Runtime::new(s, super::view, (1360.0, 860.0), Env { system_dark: false, scale: 2.0 });
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);
    Window { rt, _turn: turn }
}

fn settle(rt: &mut Runtime<State>) { for _ in 0..40 { rt.frame(1.0 / 60.0); } }

fn tap(rt: &mut Runtime<State>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element {key}"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn drag(rt: &mut Runtime<State>, key: &str, dx: f32, dy: f32) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element {key}"));
    rt.pointer_down(x, y);
    for i in 1..=12 {
        rt.pointer_move(x + dx * i as f32 / 12.0, y + dy * i as f32 / 12.0);
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(x + dx, y + dy);
    settle(rt);
}

fn chain(names: &[usize]) -> Rig { Rig::new("Test", -6.0, names.iter().map(|k| Pedal::new(*k, &[])).collect()) }

#[test]
fn next_and_previous_step_through_the_factory_tones() {
    // The header steps with ⌘← and ⌘→ from the menu; Live mode has the buttons.
    let mut rt = window(|s| s.live = true);
    let first = rt.state.rig.name.clone();
    tap(&mut rt, "live-next");
    let second = rt.state.rig.name.clone();
    assert_ne!(first, second);
    assert_eq!(catalog().tone_named(&second), Some(catalog().playable()[1]));
    tap(&mut rt, "live-prev");
    assert_eq!(rt.state.rig.name, first);
}

#[test]
fn a_row_selects_its_effect_and_its_power_button_bypasses_it() {
    let mut rt = window(|s| { s.replace_all(chain(&[0, 2, 18]), None); });
    let id = rt.state.rig.pedals[2].id;
    tap(&mut rt, &format!("fx-{id}"));
    assert_eq!(rt.state.selected, Some(2));
    tap(&mut rt, &format!("power-{id}"));
    assert!(!rt.state.rig.pedals[2].enabled);
    assert!(rt.state.dirty);
    tap(&mut rt, "stage-power");
    assert!(rt.state.rig.pedals[2].enabled);
}

#[test]
fn dragging_a_dial_up_raises_it_and_undo_puts_it_back() {
    let mut rt = window(|s| { s.replace_all(chain(&[2]), None); s.selected = Some(0); });
    let before = rt.state.rig.pedals[0].values[0];
    drag(&mut rt, "ring-0", 0.0, -60.0);
    let after = rt.state.rig.pedals[0].values[0];
    assert!(after > before, "{before} → {after}");
    tap(&mut rt, "undo");
    assert_eq!(rt.state.rig.pedals[0].values[0], before);
    tap(&mut rt, "redo");
    assert_eq!(rt.state.rig.pedals[0].values[0], after);
}

#[test]
fn dragging_an_effect_down_moves_it_in_the_chain() {
    let mut rt = window(|s| { s.replace_all(chain(&[0, 2, 18, 4]), None); });
    let id = rt.state.rig.pedals[0].id;
    drag(&mut rt, &format!("fx-{id}"), 0.0, crate::ui::chain::ROW * 2.0);
    let order: Vec<usize> = rt.state.rig.pedals.iter().map(|p| p.kind).collect();
    assert_eq!(order, vec![2, 18, 0, 4]);
    assert_eq!(rt.state.selected, Some(2));
}

#[test]
fn the_browser_loads_the_card_you_pick() {
    let mut rt = window(|_| {});
    tap(&mut rt, "preset-name");
    assert_eq!(rt.state.sheet, Some(Sheet::Browser));
    // The second preset of the first bank, at the top of the grid.
    let target = catalog().tones_in(&catalog().banks[0])[1];
    tap(&mut rt, &format!("tone-{target}"));
    assert_eq!(rt.state.browser.pick, Some(Pick::Factory(target)));
    tap(&mut rt, "load");
    assert_eq!(rt.state.sheet, None);
    assert_eq!(rt.state.rig.name, catalog().tones[target].name);
}

#[test]
fn scene_pads_switch_scenes_and_keep_each_scenes_values() {
    let mut rt = window(|s| { s.replace_all(chain(&[2]), None); s.selected = Some(0); });
    tap(&mut rt, "scene-1");
    assert_eq!(rt.state.rig.scene, 1);
    drag(&mut rt, "ring-0", 0.0, -60.0);
    let b = rt.state.rig.pedals[0].values[0];
    tap(&mut rt, "scene-0");
    assert_ne!(rt.state.rig.pedals[0].values[0], b);
    tap(&mut rt, "scene-1");
    assert_eq!(rt.state.rig.pedals[0].values[0], b);
}

#[test]
fn the_picker_adds_an_effect_after_the_selected_one() {
    let mut rt = window(|s| { s.replace_all(chain(&[0, 18]), None); s.selected = Some(0); });
    tap(&mut rt, "chain-add-row");
    assert_eq!(rt.state.sheet, Some(Sheet::Picker));
    tap(&mut rt, "pick-17");
    let order: Vec<usize> = rt.state.rig.pedals.iter().map(|p| p.kind).collect();
    assert_eq!(order, vec![0, 17, 18]);
    assert_eq!(rt.state.sheet, None);
}

#[test]
fn settings_change_the_theme() {
    let mut rt = window(|_| {});
    tap(&mut rt, "settings");
    tap(&mut rt, "settings-tabs-1");
    tap(&mut rt, "theme-carbon");
    assert_eq!(rt.state.theme.raw, "carbon");
}

#[test]
fn live_mode_opens_from_the_rail_and_its_pads_switch_scenes() {
    let mut rt = window(|s| { s.replace_all(chain(&[2, 18]), None); });
    tap(&mut rt, "tool-live");
    assert!(rt.state.live);
    tap(&mut rt, "live-scene-2");
    assert_eq!(rt.state.rig.scene, 2);
    tap(&mut rt, "live-exit");
    assert!(!rt.state.live);
}

//! The SolidCraft side: dialogs, files and the results panel.
wit_bindgen::generate!({ path: "wit", world: "deviation" });
use craft::plugin::{commands, control, files, folders, forms, types::{Datum, FieldFailure, PluginError, Value as Cell}, ui, user_storage};
use exports::craft::plugin::{entry::Guest, ui_provider};
use serde_json::{json, Value};
use crate::engine::*;

struct Plugin;
type Res<T> = Result<T, PluginError>;
const GRANT: &str = "results";
const DIR: &str = "Surface Deviation";
const STATE: &str = "Surface Deviation/results.json";
/// The colours the dialog offers as swatches, from `plugin.json`.
const MANIFEST: &str = include_str!("../../deviation-check/plugin.json");
const PANEL: &str = "deviation";
const CLOUD: &str = "Deviation map ";

fn invalid(field: &str, reason: impl ToString) -> PluginError { PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() }) }
fn run(command: &str, p: Value) -> Res<Value> { serde_json::from_str(&commands::run(command, &p.to_string())?).map_err(|e| invalid(command, e)) }
fn tile(i: usize) -> String { format!("{DIR}/map-{i:03}.ply") }

/// Body names from a selection field, or plain names from a script.
fn names(p: &Value, field: &str) -> Res<Vec<String>> {
    let v: Vec<String> = match &p[field] { Value::String(s) => vec![s.clone()], Value::Array(a) => a.iter().filter_map(|x| x.as_str().or(x["name"].as_str())).map(String::from).collect(), _ => vec![] };
    if v.is_empty() { Err(invalid(field, "pick at least one body")) } else { Ok(v) }
}

const COLORS: [&str; 6] = ["top", "middle", "bottom", "past_top", "past_bottom", "no_data"];
fn hex(c: Rgb) -> String { format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]) }
const NOT_A_COLOR: &str = "write the color as six hex digits, for example #55C864";
fn color(s: &str) -> Option<Rgb> {
    let h = s.trim().trim_start_matches('#'); if h.len() != 6 || !h.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
    let v = u32::from_str_radix(h, 16).ok()?; Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}
fn scale(p: &Value) -> Res<Scale> {
    let mut k = Scale::default(); let num = |f: &str, d: f64| p[f].as_f64().unwrap_or(d); (k.tol, k.upper, k.lower) = (num("tolerance", k.tol), num("upper", k.upper), num("lower", k.lower));
    if !(k.tol >= 0.0) { return Err(invalid("tolerance", "must be zero or more")); } if !(k.upper > k.tol) { return Err(invalid("upper", "must be larger than the tolerance")); } if !(k.lower < -k.tol) { return Err(invalid("lower", "must be below minus the tolerance, for example -1.25")); }
    let slots = [&mut k.top, &mut k.middle, &mut k.bottom, &mut k.past_top, &mut k.past_bottom, &mut k.none];
    for (f, slot) in COLORS.iter().zip(slots) {
        let Some(mut s) = p[*f].as_str() else { continue }; if s == "custom" { s = p[format!("{f}_custom")].as_str().unwrap_or(""); } *slot = color(s).ok_or_else(|| invalid(f, NOT_A_COLOR))?;
    }
    Ok(k)
}
fn settings(k: &Scale) -> Value {
    let c = [k.top, k.middle, k.bottom, k.past_top, k.past_bottom, k.none]; let mut o = json!({"tolerance": k.tol, "upper": k.upper, "lower": k.lower}); for (f, c) in COLORS.iter().zip(c) { o[*f] = json!(hex(c)); } o
}

fn body(names: &[String], label: &str, from: f32) -> Res<Soup> {
    control::progress(from, &format!("Exporting the {label}")); let file = format!("surface-deviation-{}.stl", label.replace(' ', "-"));
    commands::run("file.save_mesh", &json!({"path": format!("grant:{GRANT}/{file}"), "format": "stl", "bodies": names, "quality": "fine"}).to_string())?;
    let wrong = || invalid("folder", "choose the same folder you approved for this plugin in Preferences > Plugins");
    let size = folders::size("folder", &file)?.ok_or_else(wrong)?; let mut r = StlReader::new(); let mut at = 0;
    while at < size {
        let b = folders::read("folder", &file, at, 1 << 20)?; if b.is_empty() { break; } at += b.len() as u64; r.push(&b).map_err(|e| invalid("folder", e))?;
        control::progress(from + 0.12 * at as f32 / size as f32, &format!("Reading the {label}"));
    }
    r.end_object().map_err(|e| invalid("folder", e))?; files::write_file(GRANT, &file, b"Emptied by Surface Deviation Check after reading. Safe to delete.\n")?; let s = r.finish(); if s.t.is_empty() { return Err(invalid(label, "this body has no surface to measure")); } Ok(s)
}

fn measure(p: &Value) -> Res<Value> {
    let k = scale(p)?; let (reference, test) = (names(p, "reference")?, names(p, "test")?);
    if reference.iter().any(|n| test.contains(n)) { return Err(invalid("test", "the same body is picked as reference and test item")); }
    let side = if p["color_on"].as_str() == Some("test") { Side::Model } else { Side::Scan };
    let (r, t) = (body(&reference, "reference", 0.02)?, body(&test, "test item", 0.18)?);
    let diag = r.diagonal().max(t.diagonal()); let edge = diag / 350.0; let (src, tgt) = if side == Side::Scan { (r, t) } else { (t, r) };
    let src = src.refine(edge, 6_000_000); control::progress(0.36, "Preparing"); let tree = Target::new(&tgt, diag); let facing = tgt.facing.clone(); drop(tgt);
    let c = Comparison::run(&src, &tree, &facing, side, |f| { control::progress(0.6 + 0.3 * f as f32, "Measuring"); !control::cancelled() }).ok_or(PluginError::Cancelled)?; drop(tree);
    control::progress(0.92, "Writing the map"); let n = tiles(&src, &c, &k, 1 << 20, |i, b| files::write_file(GRANT, &tile(i), &b))?;
    user_storage::set("settings", &settings(&k).to_string())?; if let Some(f) = p["folder"].as_str() { user_storage::set("folder", &json!(f).to_string())?; }
    finish(json!({"reference": reference, "test": test, "side": if side == Side::Scan { "reference" } else { "test" }, "tiles": n}), &k, &c.stats(&k))
}
/// Save what was measured, offer the map and return the numbers.
fn finish(mut state: Value, k: &Scale, s: &Stats) -> Res<Value> {
    state["settings"] = settings(k);
    state["results"] = json!({"points": s.points, "within_pct": s.in_pct, "above_pct": s.above_pct, "below_pct": s.below_pct, "no_reference_data_pct": s.no_data_pct, "past_limits_pct": s.out_of_range_pct, "median": s.median, "p95": s.p95, "rms": s.rms, "max": s.max, "min": s.min});
    files::write_file(GRANT, STATE, state.to_string().as_bytes())?; Ok(state)
}
fn state() -> Res<Value> { files::read_file(GRANT, STATE).ok().and_then(|b| serde_json::from_slice(&b).ok()).ok_or_else(|| invalid("results", "nothing has been measured yet. Start with Surface Deviation on the Inspect tab")) }

fn panel(s: &Value) -> Res<()> {
    let (r, k) = (&s["results"], &s["settings"]); let list = |f: &str| s[f].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default();
    let f = |v: &Value| v.as_f64().unwrap_or(0.0); let pct = |n: &str| format!("{:.2} %", f(&r[n])); let mm = |n: &str| format!("{:.3} mm", f(&r[n])); let tol = f(&k["tolerance"]);
    let rows = [("Reference", list("reference")), ("Test item", list("test")), ("Colored", if s["side"] == "test" { "Test item" } else { "Reference" }.into()),
        ("Tolerance", format!("± {tol} mm")), ("Color limits", format!("{:+} to {:+} mm", f(&k["lower"]), f(&k["upper"]))),
        ("Within tolerance", pct("within_pct")), ("Above", pct("above_pct")), ("Below", pct("below_pct")), ("Past the limits", pct("past_limits_pct")), ("No reference data", pct("no_reference_data_pct")),
        ("Median", mm("median")), ("95 % are within", mm("p95")), ("RMS", mm("rms")), ("Highest", format!("{:+.3} mm", f(&r["max"]))), ("Lowest", format!("{:+.3} mm", f(&r["min"])))];
    ui::clear_data(PANEL)?; let mut d = vec![]; for (i, (a, b)) in rows.into_iter().enumerate() { for (c, v) in [("id", i.to_string()), ("item", a.to_string()), ("value", b)] { d.push(Datum { path: format!("/results/{i}/{c}"), value: Cell::Text(v) }); } }
    ui::set_data(PANEL, &d)?; ui::show_panel(PANEL, true)
}

fn saved(key: &str) -> Option<Value> { user_storage::get(key).ok().flatten().and_then(|s| serde_json::from_str(&s).ok()) }
/// Settings as the dialog holds them: a swatch where there is one, else a custom colour with its code.
fn for_dialog(mut p: Value) -> Value {
    let m: Value = serde_json::from_str(MANIFEST).unwrap_or_default(); let known: Vec<&str> = m["$defs"]["color"]["oneOf"].as_array().map(|a| a.iter().filter_map(|o| o["const"].as_str()).collect()).unwrap_or_default();
    for f in COLORS { if let Some(c) = p[f].as_str().map(String::from) { if !known.contains(&c.as_str()) { p[format!("{f}_custom")] = json!(c); p[f] = json!("custom"); } } } p
}
fn last_settings() -> Value { for_dialog(saved("settings").unwrap_or_else(|| settings(&Scale::default()))) }
/// Open the next step once the numbers are saved. Only for runs from a dialog: a script has no window, and the app would undo its run.
fn then_offer_map(s: Value) -> Res<Value> { ui::show_panel(PANEL, false)?; forms::open("show", &json!({"hide_bodies": true}).to_string())?; Ok(s) }
fn set_bodies(on: bool) -> Res<Value> { bodies_visible(&state()?, on); Ok(json!({"bodies_visible": on})) }
/// The results panel steps aside so only one panel is open; showing the map brings it back.
fn open_colors() -> Res<Value> { state()?; ui::show_panel(PANEL, false)?; forms::open("colors", &last_settings().to_string())?; Ok(json!({"opened": "colors"})) }
fn remove_map() -> Res<usize> {
    let mut n = 0; for c in run("pointcloud.list", json!({}))?["clouds"].as_array().into_iter().flatten() { if c["name"].as_str().is_some_and(|x| x.starts_with(CLOUD)) { run("pointcloud.delete", json!({"cloud": c["cloud"]}))?; n += 1; } } Ok(n)
}
fn bodies_visible(s: &Value, on: bool) { for f in ["reference", "test"] { let _ = commands::run("browser.visibility", &json!({"visible": on, "items": s[f]}).to_string()); } }
fn show(p: &Value) -> Res<Value> {
    let s = state()?; let n = s["tiles"].as_u64().unwrap_or(0) as usize; remove_map()?;
    for i in 0..n { control::progress(i as f32 / n as f32, "Loading the map"); run("pointcloud.insert", json!({"path": format!("grant:{GRANT}/{}", tile(i)), "name": format!("{CLOUD}{:03}", i + 1)}))?; }
    if p["hide_bodies"] != json!(false) { bodies_visible(&s, false); } panel(&s)?; Ok(json!({"tiles": n}))
}
fn clear() -> Res<Value> { let n = remove_map()?; if let Ok(s) = state() { bodies_visible(&s, true); } ui::show_panel(PANEL, false)?; Ok(json!({"removed": n})) }
fn recolor(p: &Value) -> Res<Value> {
    let k = scale(p)?; let s = state()?; let n = s["tiles"].as_u64().unwrap_or(0) as usize; let mut c = Comparison::empty();
    for i in 0..n { control::progress(i as f32 / n as f32, "Coloring"); let mut b = files::read_file(GRANT, &tile(i))?; if !c.repaint(&mut b, &k) { return Err(invalid("results", "a map file is damaged. Measure again")); } files::write_file(GRANT, &tile(i), &b)?; }
    user_storage::set("settings", &settings(&k).to_string())?; finish(s, &k, &c.stats(&k))
}

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Res<String> {
        let p: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        let r = match entry.as_str() { "start-colors" => open_colors(), "unhide-bodies" => set_bodies(true), "hide-bodies" => set_bodies(false), "measure" => measure(&p).and_then(then_offer_map), "colors" => recolor(&p).and_then(then_offer_map), "measure-script" => measure(&p), "colors-script" => recolor(&p), "show" => show(&p), "clear" => clear(), _ => Err(invalid("entry", entry)) }?; Ok(r.to_string())
    }
}
/// Fill the Measure dialog with what was used last. The user can still change every field.
impl exports::craft::plugin::dialog_provider::Guest for Plugin {
    fn update_fields(entry: String, values: String) -> Res<String> {
        let (mut o, now) = (json!({}), serde_json::from_str::<Value>(&values).unwrap_or_default());
        if entry.starts_with("measure") {
            for (k, v) in last_settings().as_object().into_iter().flatten() { o[k] = json!({"default": v}); }
            if let Some(f) = saved("folder") { o["folder"] = json!({"default": f}); }
        }
        for f in COLORS { let c = format!("{f}_custom"); if now[f] == "custom" && now[&c].as_str().is_some_and(|s| color(s).is_none()) { o[&c]["hint"] = json!("Not a color yet. Use six hex digits, like #55C864."); } }
        Ok(o.to_string())
    }
}
/// The panel, as `plugin.json` declares it.
impl ui_provider::Guest for Plugin {
    fn describe() -> ui::Declarations {
        let b = |label: &str, entry: &str| ui::ButtonSpec { label: label.into(), icon: None, entry: entry.into() }; let c = |key: &str, label: &str| ui::Column { key: key.into(), label: label.into(), unit: None };
        let nodes = [ui::Widget::Group(vec![1, 2, 3]), ui::Widget::Toolbar(vec![b("Unhide bodies", "unhide-bodies"), b("Hide bodies", "hide-bodies")]), ui::Widget::Toolbar(vec![b("Colors…", "start-colors"), b("Clear map, unhide bodies", "clear")]),
            ui::Widget::Table(ui::TableSpec { bind: "/results".into(), row_id: "id".into(), columns: vec![c("item", "Result"), c("value", "Value")], select: ui::SelectionMode::None, on_select: None, on_edit: None })];
        ui::Declarations { ui_version: 1, workspaces: vec![], panels: vec![ui::PanelSpec { id: PANEL.into(), title: "Deviation Results".into(), zones: vec![ui::DockZone::Right, ui::DockZone::Left, ui::DockZone::Bottom], layout: ui::Layout { root: 0, nodes: nodes.into_iter().map(|widget| ui::Node { widget }).collect() } }] }
    }
    fn on_event(_: ui::UiEvent) -> Res<()> { Ok(()) }
    fn on_enter(_: String) -> Res<()> { Ok(()) }
    fn on_exit(_: String) -> Res<()> { Ok(()) }
}
export!(Plugin);

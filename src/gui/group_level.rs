//! Group nodes in the node editor (a child of `node_editor`): the editor
//! shows one level at a time (the top, or an open group). A group on the
//! level draws as a node box with an input port per group input and an
//! output port per output; inside an open group, each of its inputs is a
//! stub with an output port and each output a stub with an input port.
//! Wires to and from what isn't on the level are drawn to those ports.
//! Double-click or Enter opens a group, Shift+Enter or the breadcrumb goes
//! back out; ⌥G groups the selection, ⌥⇧G takes a group apart.

use super::*;
use arclight::groups::{self, Target};
use egui::KeyboardShortcut;

/// A group's box on the level shown.
pub(super) struct GroupBox {
    pub id: String,
    pub title: String,
    pub r: Rect,
    pub n_in: usize,
    pub n_out: usize,
    pub count: usize,
}

/// An open group's input or output stub (`k`: its port).
pub(super) struct Stub {
    pub k: usize,
    pub r: Rect,
    pub name: String,
}

/// What's drawn for groups on the level shown.
#[derive(Default)]
pub(super) struct Level {
    pub boxes: Vec<GroupBox>,
    pub ins: Vec<Stub>,
    pub outs: Vec<Stub>,
}

/// A group port under the pointer.
pub(super) enum GroupPort {
    /// Input `k` of group box `.0`.
    In(String, usize),
    /// A group box's output port: the inner node it offers.
    Out(String),
    /// The open group's input stub `k` (its output port).
    StubOut(usize),
    /// The open group's output stub `k` (its input port).
    StubIn(usize),
}

const GROUP_COLOR: Color32 = Color32::from_rgb(64, 74, 96);
const STUB_COLOR: Color32 = Color32::from_rgb(52, 58, 70);

fn side_port(r: Rect, right: bool, k: usize, n: usize) -> Pos2 {
    Pos2::new(if right { r.right() } else { r.left() }, r.top() + r.height() * (k + 1) as f32 / (n + 1) as f32)
}

impl NodeEditor {
    /// The level's group boxes and the open group's stubs, on screen.
    pub(super) fn level_geo(&self, doc: &Doc) -> Level {
        let level = doc.level();
        let boxes = doc
            .graph
            .groups
            .iter()
            .filter(|g| g.parent.as_deref() == level)
            .map(|g| GroupBox {
                id: g.id.clone(),
                title: if g.title.is_empty() { g.id.clone() } else { g.title.clone() },
                r: self.node_rect(g.pos),
                n_in: g.inputs.len(),
                n_out: g.outputs.len(),
                count: groups::descendants(&doc.graph, &g.id).0.len(),
            })
            .collect();
        let open = level.and_then(|l| doc.graph.groups.iter().find(|g| g.id == l));
        let stub = |k: usize, pos: [f32; 2], name: &str| Stub { k, r: self.node_rect(pos).with_max_y(self.node_rect(pos).top() + NODE_H * 0.6 * self.zoom), name: name.to_string() };
        Level {
            boxes,
            ins: open.map_or(Vec::new(), |g| g.inputs.iter().enumerate().map(|(k, i)| stub(k, i.pos, &i.name)).collect()),
            outs: open.map_or(Vec::new(), |g| g.outputs.iter().enumerate().map(|(k, o)| stub(k, o.pos, &o.name)).collect()),
        }
    }

    /// Where a wire from `src` (into inner port `t`, if known) starts on
    /// the level: its node, the output port of the group box holding it,
    /// or (from outside the open group) the stub of the input feeding `t`.
    fn src_point(&self, doc: &Doc, lv: &Level, src: &str, t: Option<&Target>) -> Option<Pos2> {
        if src.is_empty() {
            return None;
        }
        if doc.shown(src) {
            return doc.node(src).map(|n| Self::out_port(self.node_rect(n.pos.unwrap_or([0.0, 0.0]))));
        }
        if let Some(b) = lv.boxes.iter().find(|b| groups::inside(&doc.graph, src, &b.id)) {
            let g = doc.graph.groups.iter().find(|g| g.id == b.id)?;
            let k = g.outputs.iter().position(|o| o.node == src)?;
            return Some(side_port(b.r, true, k, b.n_out));
        }
        let open = doc.graph.groups.iter().find(|g| Some(g.id.as_str()) == doc.level())?;
        let k = open.inputs.iter().position(|i| t.is_some_and(|t| i.targets.contains(t)))?;
        lv.ins.iter().find(|s| s.k == k).map(|s| Self::out_port(s.r))
    }

    /// Draw the wires that reach past the level: into group boxes, out of
    /// them, from the open group's input stubs and into its output stubs.
    /// (Wires between two nodes on the level are drawn as before.)
    pub(super) fn level_wires(&self, doc: &Doc, lv: &Level, painter: &egui::Painter, stroke: Stroke) {
        let draw = |a: Pos2, b: Pos2| {
            painter.add(bezier(a, b, stroke, self.straight_wires));
        };
        for n in &doc.graph.nodes {
            for (port, src) in n.inputs.iter().enumerate() {
                if src.is_empty() {
                    continue;
                }
                let t = Target { node: n.id.clone(), port };
                let b = if doc.shown(&n.id) {
                    if doc.shown(src) {
                        continue;
                    }
                    Self::in_port(self.node_rect(n.pos.unwrap_or([0.0, 0.0])), port, n.inputs.len())
                } else if let Some(gb) = lv.boxes.iter().find(|gb| groups::inside(&doc.graph, &n.id, &gb.id)) {
                    if groups::inside(&doc.graph, src, &gb.id) {
                        continue;
                    }
                    let g = doc.graph.groups.iter().find(|g| g.id == gb.id);
                    let Some(k) = g.and_then(|g| g.inputs.iter().position(|i| i.targets.contains(&t))) else { continue };
                    side_port(gb.r, false, k, gb.n_in)
                } else {
                    continue;
                };
                if let Some(a) = self.src_point(doc, lv, src, Some(&t)) {
                    draw(a, b);
                }
            }
        }
        if let Some(open) = doc.graph.groups.iter().find(|g| Some(g.id.as_str()) == doc.level()) {
            for s in &lv.outs {
                if let Some(a) = open.outputs.get(s.k).and_then(|o| self.src_point(doc, lv, &o.node, None)) {
                    draw(a, Pos2::new(s.r.left(), s.r.center().y));
                }
            }
        }
    }

    /// The group port within reach of screen point `p`.
    pub(super) fn group_port_at(doc: &Doc, lv: &Level, p: Pos2) -> Option<GroupPort> {
        let near = |q: Pos2| q.distance(p) < PORT_R * 2.5;
        for b in &lv.boxes {
            if let Some(k) = (0..b.n_in).find(|&k| near(side_port(b.r, false, k, b.n_in))) {
                return Some(GroupPort::In(b.id.clone(), k));
            }
            if let Some(k) = (0..b.n_out).find(|&k| near(side_port(b.r, true, k, b.n_out))) {
                let g = doc.graph.groups.iter().find(|g| g.id == b.id)?;
                return Some(GroupPort::Out(g.outputs.get(k)?.node.clone()));
            }
        }
        if let Some(s) = lv.ins.iter().find(|s| near(Self::out_port(s.r))) {
            return Some(GroupPort::StubOut(s.k));
        }
        lv.outs.iter().find(|s| near(Pos2::new(s.r.left(), s.r.center().y))).map(|s| GroupPort::StubIn(s.k))
    }

    /// Where an in-progress wire from a group port is anchored.
    pub(super) fn group_anchor(&self, doc: &Doc, lv: &Level, wire: &Wire) -> Option<Pos2> {
        match wire {
            Wire::FromGroupInput(gid, k) => lv.boxes.iter().find(|b| b.id == *gid).map(|b| side_port(b.r, false, *k, b.n_in)),
            Wire::FromStub(k) => lv.ins.iter().find(|s| s.k == *k).map(|s| Self::out_port(s.r)),
            Wire::ToStub(k) => lv.outs.iter().find(|s| s.k == *k).map(|s| Pos2::new(s.r.left(), s.r.center().y)),
            Wire::FromOutput(src) => self.src_point(doc, lv, src, None),
            Wire::FromInput(..) => None,
        }
    }

    /// A wire let go at `p`: connected here when it starts or ends at a
    /// group port (None: done); else handed back for the node rules.
    pub(super) fn release_on_groups(&self, doc: &mut Doc, lv: &Level, geo: &[(String, String, Rect, usize)], wire: Wire, p: Pos2) -> Option<Wire> {
        let level = doc.level().map(str::to_string);
        let at = Self::group_port_at(doc, lv, p);
        let node_out = || Self::output_at(geo, p).or_else(|| match Self::group_port_at(doc, lv, p) {
            Some(GroupPort::Out(n)) => Some(n),
            _ => None,
        });
        let l = level.clone().unwrap_or_default();
        let done = match (&wire, at) {
            (Wire::FromOutput(src), Some(GroupPort::In(gid, k))) => groups::feed(&mut doc.graph, &gid, k, src),
            (Wire::FromOutput(src), Some(GroupPort::StubIn(k))) => groups::set_output(&mut doc.graph, &l, k, src),
            (Wire::FromInput(dst, i), Some(GroupPort::Out(src))) => {
                doc.connect(&src, dst, *i);
                return None;
            }
            (Wire::FromInput(dst, i), Some(GroupPort::StubOut(k))) => groups::attach(&mut doc.graph, &l, k, Target { node: dst.clone(), port: *i }),
            (Wire::FromOutput(_) | Wire::FromInput(..), _) => return Some(wire),
            (Wire::FromGroupInput(gid, k), Some(GroupPort::StubOut(k2))) => {
                let targets = Self::targets(doc, gid, *k);
                targets.into_iter().map(|t| groups::attach(&mut doc.graph, &l, k2, t)).fold(false, |a, b| a | b)
            }
            (Wire::FromGroupInput(gid, k), _) => match node_out() {
                Some(src) => groups::feed(&mut doc.graph, gid, *k, &src),
                None => false,
            },
            (Wire::FromStub(k), Some(GroupPort::In(gid, k2))) => {
                let targets = Self::targets(doc, &gid, k2);
                targets.into_iter().map(|t| groups::attach(&mut doc.graph, &l, *k, t)).fold(false, |a, b| a | b)
            }
            (Wire::FromStub(k), _) => match self.input_at(geo, p) {
                Some((dst, i)) => groups::attach(&mut doc.graph, &l, *k, Target { node: dst, port: i }),
                None => false,
            },
            (Wire::ToStub(k), _) => match node_out() {
                Some(src) => groups::set_output(&mut doc.graph, &l, *k, &src),
                None => false,
            },
        };
        if done {
            doc.changed();
        }
        None
    }

    /// The inner ports group `gid`'s input `k` feeds.
    fn targets(doc: &Doc, gid: &str, k: usize) -> Vec<Target> {
        doc.graph.groups.iter().find(|x| x.id == gid).and_then(|x| x.inputs.get(k)).map(|i| i.targets.clone()).unwrap_or_default()
    }

    /// Draw the level's group boxes and the open group's stubs, and handle
    /// them: a box selects, drags (with the selection), opens on
    /// double-click and has a menu; a stub drags; their ports start wires.
    pub(super) fn groups_ui(&mut self, ui: &mut egui::Ui, painter: &egui::Painter, doc: &mut Doc, lv: &Level, mods: Modifiers) {
        let z = self.zoom;
        let font = |s: f32| FontId::proportional((s * z).max(s * 0.7));
        for b in &lv.boxes {
            let resp = ui.interact(b.r, Id::unique(("group", &b.id)), Sense::click_and_drag());
            if resp.clicked() || (resp.drag_started_by(egui::PointerButton::Primary) && !doc.is_selected(&b.id)) {
                if mods.shift || mods.command {
                    doc.toggle_selected(&b.id);
                } else {
                    doc.select_only(&b.id);
                }
            }
            if resp.dragged_by(egui::PointerButton::Primary) {
                let d = resp.drag_delta() / z;
                let moving = doc.selection();
                doc.move_nodes(if moving.len() <= 1 { std::slice::from_ref(&b.id) } else { &moving }, [d.x, d.y]);
            }
            if resp.double_clicked() {
                doc.open_group(&b.id);
            }
            resp.context_menu(|ui| self.group_menu(ui, doc, &b.id));
            // A stack of two cards: a group.
            painter.rect_filled(b.r.translate(Vec2::splat(6.0 * z)), 6.0 * z, GROUP_COLOR.gamma_multiply(0.6));
            painter.rect_filled(b.r, 6.0 * z, GROUP_COLOR);
            let outline = if doc.is_selected(&b.id) { Stroke::new(2.0, SELECTED) } else { Stroke::new(1.0, Color32::from_black_alpha(140)) };
            painter.rect_stroke(b.r, 6.0 * z, outline, egui::StrokeKind::Outside);
            painter.text(Pos2::new(b.r.center().x, b.r.top() + 15.0 * z), Align2::CENTER_CENTER, &b.title, font(13.0), Color32::WHITE);
            if z > 0.6 {
                let sub = format!("Group · {} node{}", b.count, if b.count == 1 { "" } else { "s" });
                painter.text(Pos2::new(b.r.center().x, b.r.top() + 33.0 * z), Align2::CENTER_CENTER, sub, font(10.5), Color32::from_white_alpha(170));
            }
        }
        // Stubs: dragged to place them.
        let level = doc.level().map(str::to_string);
        for (stubs, input) in [(&lv.ins, true), (&lv.outs, false)] {
            for s in stubs {
                let resp = ui.interact(s.r, Id::unique(("group-stub", input, s.k)), Sense::drag());
                if resp.dragged_by(egui::PointerButton::Primary) {
                    let d = resp.drag_delta() / z;
                    if let Some(g) = doc.graph.groups.iter_mut().find(|g| Some(&g.id) == level.as_ref()) {
                        let pos = if input { g.inputs.get_mut(s.k).map(|i| &mut i.pos) } else { g.outputs.get_mut(s.k).map(|o| &mut o.pos) };
                        if let Some(p) = pos {
                            p[0] += d.x;
                            p[1] += d.y;
                        }
                        doc.touched();
                    }
                }
                painter.rect_filled(s.r, 10.0 * z, STUB_COLOR);
                painter.rect_stroke(s.r, 10.0 * z, Stroke::new(1.0, Color32::from_gray(110)), egui::StrokeKind::Outside);
                let label = format!("{} {}", if input { "Input" } else { "Output" }, s.k + 1);
                let name = if s.name.is_empty() { label } else { format!("{label}: {}", s.name) };
                painter.text(s.r.center(), Align2::CENTER_CENTER, name, font(11.0), Color32::from_gray(220));
            }
        }
        // Ports, after the bodies so they win.
        for b in &lv.boxes {
            for k in 0..b.n_in {
                let p = side_port(b.r, false, k, b.n_in);
                let resp = ui.interact(Rect::from_center_size(p, Vec2::splat(PORT_R * 3.0)), Id::unique(("group-in", &b.id, k)), Sense::drag());
                if resp.drag_started() {
                    let src = groups::source(&doc.graph, &b.id, k).unwrap_or_default();
                    if src.is_empty() {
                        self.wire = Some(Wire::FromGroupInput(b.id.clone(), k));
                    } else if groups::feed(&mut doc.graph, &b.id, k, "") {
                        doc.changed();
                        self.wire = Some(Wire::FromOutput(src));
                    }
                }
                let hot = resp.hovered() || resp.dragged();
                port_dot(painter, p, z, PortKind::Input, hot, false, false, false);
                if z > 0.6 {
                    let name = doc.graph.groups.iter().find(|g| g.id == b.id).and_then(|g| g.inputs.get(k)).map_or(String::new(), |i| i.name.clone());
                    painter.text(p + Vec2::new(-PORT_R * 1.4, -PORT_R * 0.6), Align2::RIGHT_BOTTOM, name, FontId::proportional((10.0 * z).max(8.0)), Color32::from_gray(210));
                }
            }
            for k in 0..b.n_out {
                let p = side_port(b.r, true, k, b.n_out);
                let resp = ui.interact(Rect::from_center_size(p, Vec2::splat(PORT_R * 3.0)), Id::unique(("group-out", &b.id, k)), Sense::drag());
                if resp.drag_started() {
                    if let Some(o) = doc.graph.groups.iter().find(|g| g.id == b.id).and_then(|g| g.outputs.get(k)) {
                        self.wire = Some(Wire::FromOutput(o.node.clone()));
                    }
                }
                port_dot(painter, p, z, PortKind::Output, resp.hovered() || resp.dragged(), false, false, false);
            }
        }
        for s in &lv.ins {
            let p = Self::out_port(s.r);
            let resp = ui.interact(Rect::from_center_size(p, Vec2::splat(PORT_R * 3.0)), Id::unique(("stub-out", s.k)), Sense::drag());
            if resp.drag_started() {
                self.wire = Some(Wire::FromStub(s.k));
            }
            port_dot(painter, p, z, PortKind::Output, resp.hovered() || resp.dragged(), false, false, false);
        }
        for s in &lv.outs {
            let p = Pos2::new(s.r.left(), s.r.center().y);
            let resp = ui.interact(Rect::from_center_size(p, Vec2::splat(PORT_R * 3.0)), Id::unique(("stub-in", s.k)), Sense::drag());
            if resp.drag_started() {
                self.wire = Some(Wire::ToStub(s.k));
            }
            port_dot(painter, p, z, PortKind::Input, resp.hovered() || resp.dragged(), false, false, false);
        }
    }

    /// A group's right-click menu: its title, Open, Ungroup, Delete.
    fn group_menu(&mut self, ui: &mut egui::Ui, doc: &mut Doc, id: &str) {
        if !doc.is_selected(id) {
            doc.select_only(id);
        }
        let mut edited = false;
        if let Some(g) = doc.graph.groups.iter_mut().find(|g| g.id == id) {
            ui.horizontal(|ui| {
                ui.label("Title");
                edited = ui.text_edit_singleline(&mut g.title).changed();
            });
        }
        if edited {
            doc.touched();
        }
        ui.separator();
        if ui.add(egui::Button::new("Open group").shortcut_text("↩")).clicked() {
            doc.open_group(id);
            ui.close();
        }
        if ui.add(egui::Button::new("Ungroup").shortcut_text(ui.ctx().format_shortcut(&UNGROUP_NODES))).clicked() {
            doc.ungroup(id);
            ui.close();
        }
        if ui.add(egui::Button::new("Delete group and its nodes").shortcut_text("⌫")).clicked() {
            doc.delete_selection();
            ui.close();
        }
    }

    /// Group keys over the graph: ⌥G groups the selection, ⌥⇧G takes the
    /// selected groups apart, Enter opens the selected group, Shift+Enter
    /// goes up a level. True when one was used.
    pub(super) fn group_keys(&mut self, ctx: &egui::Context, doc: &mut Doc) -> bool {
        let consume = |s: &KeyboardShortcut| ctx.input_mut(|i| i.consume_shortcut(s));
        // (Shifted ones first: a plain match ignores Shift.)
        if consume(&UNGROUP_NODES) {
            let picked: Vec<String> = doc.selection().into_iter().filter(|id| groups::is_group(&doc.graph, id)).collect();
            for id in picked {
                doc.ungroup(&id);
            }
        } else if consume(&GROUP_NODES) {
            doc.group_nodes();
        } else if consume(&KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter)) {
            doc.close_to(doc.levels.len().saturating_sub(1));
        } else if consume(&KeyboardShortcut::new(Modifiers::NONE, Key::Enter)) {
            match doc.selection().as_slice() {
                [id] if groups::is_group(&doc.graph, id) => {
                    let id = id.clone();
                    doc.open_group(&id);
                }
                _ => return false,
            }
        } else {
            return false;
        }
        self.fit_pending = !doc.levels.is_empty() || self.fit_pending;
        true
    }

    /// The path to the open group, top-left: each crumb goes back there.
    pub(super) fn breadcrumb(&mut self, ui: &egui::Ui, doc: &mut Doc) {
        if doc.levels.is_empty() {
            return;
        }
        let titles: Vec<String> = doc.levels.iter().map(|l| doc.graph.groups.iter().find(|g| g.id == *l).map_or(l.clone(), |g| if g.title.is_empty() { g.id.clone() } else { g.title.clone() })).collect();
        let mut go: Option<usize> = None;
        egui::Area::new(Id::unique("group_breadcrumb")).fixed_pos(self.rect.left_top() + Vec2::new(8.0, 8.0)).order(egui::Order::Middle).show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui.link("Top").on_hover_text("Back to the top level (⇧↩ goes up one)").clicked() {
                        go = Some(0);
                    }
                    for (k, t) in titles.iter().enumerate() {
                        ui.label("›");
                        if k + 1 == titles.len() {
                            ui.strong(t);
                        } else if ui.link(t).clicked() {
                            go = Some(k + 1);
                        }
                    }
                });
            });
        });
        if let Some(depth) = go {
            doc.close_to(depth);
            self.fit_pending = true;
        }
    }
}

/// ⌥G groups the selected nodes into a group node, ⌥⇧G ungroups (⌘G and
/// ⌘⇧G are the backdrop's).
pub const GROUP_NODES: KeyboardShortcut = KeyboardShortcut::new(Modifiers::ALT, Key::G);
pub const UNGROUP_NODES: KeyboardShortcut = KeyboardShortcut::new(Modifiers::ALT.plus(Modifiers::SHIFT), Key::G);

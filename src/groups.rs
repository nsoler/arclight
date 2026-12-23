//! Group nodes: a set of nodes shown as one node in the node editor, opened
//! as its own level. Storage is flat: every node stays in
//! [`Graph::nodes`] under its own id with its wires as they are, and a
//! [`Group`] only lists which nodes (and backdrops) sit inside it, its
//! parent group, and the order and places of its ports. The engine never
//! reads groups, so grouping changes no render, cache key or GPU path.

use crate::graph::{Graph, NODE_H, NODE_W};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// One group node.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Group {
    pub id: String,
    #[serde(default)]
    pub title: String,
    /// Its box's top-left corner on its parent's level.
    pub pos: [f32; 2],
    /// The group it sits in; None: the top level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// The nodes directly inside it (deeper ones belong to child groups).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nodes: Vec<String>,
    /// The backdrops on its level.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub backdrops: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inputs: Vec<Input>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outputs: Vec<Output>,
}

/// An input port: one outside source feeding inner ports. Its source is
/// whatever its targets are wired to (all the same; "" for unconnected).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Input {
    #[serde(default)]
    pub name: String,
    pub targets: Vec<Target>,
    /// Its stub inside the group.
    pub pos: [f32; 2],
}

/// An inner node's input port.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Target {
    pub node: String,
    pub port: usize,
}

/// An output port: an inner node offered to the level outside.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Output {
    #[serde(default)]
    pub name: String,
    pub node: String,
    /// Its stub inside the group.
    pub pos: [f32; 2],
}

/// Who holds what: each node, backdrop and group id → the group it sits
/// directly in.
fn owners(g: &Graph) -> HashMap<&str, &str> {
    let mut m = HashMap::new();
    for gr in &g.groups {
        for id in gr.nodes.iter().chain(&gr.backdrops) {
            m.entry(id.as_str()).or_insert(gr.id.as_str());
        }
        if let Some(p) = &gr.parent {
            m.insert(gr.id.as_str(), p.as_str());
        }
    }
    m
}

/// The group a node, backdrop or group sits directly in; None: the top level.
pub fn level_of<'a>(g: &'a Graph, id: &str) -> Option<&'a str> {
    if let Some(gr) = g.groups.iter().find(|gr| gr.id == id) {
        return gr.parent.as_deref();
    }
    g.groups.iter().find(|gr| gr.nodes.iter().chain(&gr.backdrops).any(|n| n == id)).map(|gr| gr.id.as_str())
}

/// Whether `id` is `gid` or inside it at any depth.
fn within(owners: &HashMap<&str, &str>, id: &str, gid: &str) -> bool {
    let mut at = id;
    // Bounded: a malformed (cyclic) parent chain can't hang.
    for _ in 0..=owners.len() {
        if at == gid {
            return true;
        }
        match owners.get(at) {
            Some(p) => at = p,
            None => return false,
        }
    }
    false
}

/// Whether `id` (a node, backdrop or group) is `gid` or inside it at any depth.
pub fn inside(g: &Graph, id: &str, gid: &str) -> bool {
    within(&owners(g), id, gid)
}

/// Every node, backdrop and group inside `gid` at any depth.
pub fn descendants(g: &Graph, gid: &str) -> (Vec<String>, Vec<String>, Vec<String>) {
    let o = owners(g);
    let inside = |id: &str| id != gid && within(&o, id, gid);
    (
        g.nodes.iter().filter(|n| inside(&n.id)).map(|n| n.id.clone()).collect(),
        g.backdrops.iter().filter(|b| inside(&b.id)).map(|b| b.id.clone()).collect(),
        g.groups.iter().filter(|gr| inside(&gr.id)).map(|gr| gr.id.clone()).collect(),
    )
}

/// Ids taken by nodes, backdrops or groups.
fn taken(g: &Graph) -> HashSet<&str> {
    g.nodes.iter().map(|n| n.id.as_str()).chain(g.backdrops.iter().map(|b| b.id.as_str())).chain(g.groups.iter().map(|gr| gr.id.as_str())).collect()
}

/// The middle of the boxes of these nodes, backdrops and groups (all on one level).
fn center(g: &Graph, nodes: &[String], backdrops: &[String], groups: &[String]) -> [f32; 2] {
    let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    let mut grow = |a: [f32; 2], b: [f32; 2]| {
        for k in 0..2 {
            lo[k] = lo[k].min(a[k]);
            hi[k] = hi[k].max(b[k]);
        }
    };
    for n in g.nodes.iter().filter(|n| nodes.contains(&n.id)) {
        let (a, b) = n.bounds();
        grow(a, b);
    }
    for b in g.backdrops.iter().filter(|b| backdrops.contains(&b.id)) {
        grow(b.pos, [b.pos[0] + b.size[0], b.pos[1] + b.size[1]]);
    }
    for gr in g.groups.iter().filter(|gr| groups.contains(&gr.id)) {
        grow(gr.pos, [gr.pos[0] + NODE_W, gr.pos[1] + NODE_H]);
    }
    if !lo[0].is_finite() {
        return [0.0, 0.0];
    }
    [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0]
}

/// Put `ids` (nodes, backdrops and groups, all on one level) into a new
/// group on that level, in their place; its id. Its inputs are the outside
/// sources wired in (one per source, feeding all the ports it fed), its
/// outputs the inside nodes used outside (else the ones nothing inside
/// uses). Inner positions stay as they were; wires crossing the boundary
/// lose their bends.
pub fn group(g: &mut Graph, ids: &[String], title: &str) -> Result<String, String> {
    if ids.is_empty() {
        return Err("nothing to group".into());
    }
    let all = taken(g);
    if let Some(bad) = ids.iter().find(|id| !all.contains(id.as_str())) {
        return Err(format!("no node, backdrop or group '{bad}'"));
    }
    let level = level_of(g, &ids[0]).map(str::to_string);
    if let Some(other) = ids.iter().find(|id| level_of(g, id) != level.as_deref()) {
        return Err(format!("'{other}' is on another level than '{}'", ids[0]));
    }
    let is = |set: &dyn Fn(&str) -> bool| ids.iter().filter(|id| set(id)).cloned().collect::<Vec<_>>();
    let nodes = is(&|id| g.node(id).is_some());
    let backdrops = is(&|id| g.backdrop(id).is_some());
    let groups = is(&|id| g.groups.iter().any(|gr| gr.id == id));
    let mut n = 1;
    while all.contains(format!("group{n}").as_str()) {
        n += 1;
    }
    let gid = format!("group{n}");
    let c = center(g, &nodes, &backdrops, &groups);
    // Move them in.
    for gr in &mut g.groups {
        gr.nodes.retain(|id| !nodes.contains(id));
        gr.backdrops.retain(|id| !backdrops.contains(id));
        if groups.contains(&gr.id) {
            gr.parent = Some(gid.clone());
        }
    }
    g.groups.push(Group { id: gid.clone(), title: title.into(), pos: [c[0] - NODE_W / 2.0, c[1] - NODE_H / 2.0], parent: level, nodes, backdrops, inputs: Vec::new(), outputs: Vec::new() });
    let o = owners(g);
    let inside = |id: &str| within(&o, id, &gid);
    let crossing: HashSet<(String, String)> = g.nodes.iter().flat_map(|n| n.inputs.iter().map(move |s| (s.clone(), n.id.clone()))).filter(|(s, d)| !s.is_empty() && inside(s) != inside(d)).collect();
    drop(o);
    g.bends.retain(|b| !crossing.contains(&(b.src.clone(), b.dst.clone())));
    normalize(g);
    Ok(gid)
}

/// Take group `gid` apart: what was directly in it goes to its parent's
/// level, shifted so it sits where the group box was. Grouping and
/// ungrouping without moving anything puts every node back exactly. The
/// ids it held.
pub fn ungroup(g: &mut Graph, gid: &str) -> Result<Vec<String>, String> {
    let k = g.groups.iter().position(|gr| gr.id == gid).ok_or_else(|| format!("no group '{gid}'"))?;
    let gr = g.groups.remove(k);
    let children: Vec<String> = g.groups.iter().filter(|c| c.parent.as_deref() == Some(gid)).map(|c| c.id.clone()).collect();
    let c = center(g, &gr.nodes, &gr.backdrops, &children);
    let d = [gr.pos[0] + NODE_W / 2.0 - c[0], gr.pos[1] + NODE_H / 2.0 - c[1]];
    let mv = |p: &mut [f32; 2]| {
        p[0] += d[0];
        p[1] += d[1];
    };
    for n in g.nodes.iter_mut().filter(|n| gr.nodes.contains(&n.id)) {
        if let Some(p) = &mut n.pos {
            mv(p);
        }
    }
    for b in g.backdrops.iter_mut().filter(|b| gr.backdrops.contains(&b.id)) {
        mv(&mut b.pos);
    }
    for b in g.bends.iter_mut().filter(|b| gr.nodes.contains(&b.src) && gr.nodes.contains(&b.dst)) {
        b.points.iter_mut().for_each(mv);
    }
    for c in g.groups.iter_mut() {
        if c.parent.as_deref() == Some(gid) {
            c.parent = gr.parent.clone();
            mv(&mut c.pos);
        }
        if Some(&c.id) == gr.parent.as_ref() {
            c.nodes.extend(gr.nodes.iter().cloned());
            c.backdrops.extend(gr.backdrops.iter().cloned());
        }
    }
    normalize(g);
    Ok(gr.nodes.into_iter().chain(gr.backdrops).chain(children).collect())
}

/// Delete group `gid` and everything inside it; wires from what's gone
/// into what stays are cut.
pub fn delete(g: &mut Graph, gid: &str) {
    let (nodes, backdrops, mut groups) = descendants(g, gid);
    groups.push(gid.to_string());
    g.nodes.retain(|n| !nodes.contains(&n.id));
    g.backdrops.retain(|b| !backdrops.contains(&b.id));
    g.groups.retain(|gr| !groups.contains(&gr.id));
    for n in &mut g.nodes {
        for i in &mut n.inputs {
            if nodes.contains(i) {
                i.clear();
            }
        }
    }
    g.prune_bends();
    normalize(g);
}

/// Follow a node's or backdrop's new id.
pub fn rename(g: &mut Graph, old: &str, new: &str) {
    for gr in &mut g.groups {
        for id in gr.nodes.iter_mut().chain(&mut gr.backdrops) {
            if id == old {
                *id = new.into();
            }
        }
        gr.inputs.iter_mut().flat_map(|i| &mut i.targets).filter(|t| t.node == old).for_each(|t| t.node = new.into());
        gr.outputs.iter_mut().filter(|o| o.node == old).for_each(|o| o.node = new.into());
    }
}

/// Bring the groups in line with the graph after any edit (here or from
/// MCP / Python): members and ports that are gone dropped, a member listed
/// twice kept in its first group, lost parents and parent cycles sent to
/// the top level; per group, a port whose targets now disagree split by
/// source, targets rewired from inside dropped, a crossing wire no port
/// covers given a new one, and an inner node used outside given an output.
pub fn normalize(g: &mut Graph) {
    if g.groups.is_empty() {
        return;
    }
    let ids: HashSet<String> = g.groups.iter().map(|gr| gr.id.clone()).collect();
    for gr in &mut g.groups {
        if gr.parent.as_ref().is_some_and(|p| !ids.contains(p) || *p == gr.id) {
            gr.parent = None;
        }
    }
    // Break parent cycles.
    for k in 0..g.groups.len() {
        let mut at = g.groups[k].parent.clone();
        for _ in 0..g.groups.len() {
            match at {
                Some(p) if p == g.groups[k].id => {
                    g.groups[k].parent = None;
                    break;
                }
                Some(p) => at = g.groups.iter().find(|gr| gr.id == p).and_then(|gr| gr.parent.clone()),
                None => break,
            }
        }
    }
    let nodes: HashSet<String> = g.nodes.iter().map(|n| n.id.clone()).collect();
    let backdrops: HashSet<String> = g.backdrops.iter().map(|b| b.id.clone()).collect();
    let mut seen = HashSet::new();
    for gr in &mut g.groups {
        gr.nodes.retain(|id| nodes.contains(id) && seen.insert(id.clone()));
        gr.backdrops.retain(|id| backdrops.contains(id) && seen.insert(id.clone()));
    }
    let src_of = |t: &Target| -> Option<String> { g.node(&t.node).and_then(|n| n.inputs.get(t.port)).cloned() };
    let o = owners(g);
    let mut fixed = Vec::with_capacity(g.groups.len());
    for gr in &g.groups {
        let inside = |id: &str| within(&o, id, &gr.id);
        // Inputs: live targets fed from outside (or unconnected), split by source.
        let mut inputs: Vec<(String, Input)> = Vec::new();
        for i in &gr.inputs {
            let mut by: Vec<(String, Vec<Target>)> = Vec::new();
            for t in &i.targets {
                let Some(s) = src_of(t).filter(|_| inside(&t.node)) else { continue };
                if !s.is_empty() && inside(&s) {
                    continue;
                }
                match by.iter_mut().find(|(b, _)| *b == s) {
                    Some((_, ts)) => ts.push(t.clone()),
                    None => by.push((s, vec![t.clone()])),
                }
            }
            // Some disconnected inside, the rest still fed: those left the port.
            if by.len() > 1 {
                by.retain(|(s, _)| !s.is_empty());
            }
            for (n, (s, targets)) in by.into_iter().enumerate() {
                let pos = if n == 0 { i.pos } else { [i.pos[0], i.pos[1] + (NODE_H + 20.0) * n as f32] };
                let name = if n == 0 { i.name.clone() } else { s.clone() };
                // One port per source: a split-off joins a port it already has.
                match inputs.iter_mut().find(|(src, _)| !s.is_empty() && *src == s) {
                    Some((_, same)) => same.targets.extend(targets),
                    None => inputs.push((s, Input { name, targets, pos })),
                }
            }
        }
        // Crossing wires no port covers.
        let covered: HashSet<Target> = inputs.iter().flat_map(|(_, i)| i.targets.iter().cloned()).collect();
        let fresh: Vec<(String, Target)> = g
            .nodes
            .iter()
            .filter(|n| inside(&n.id))
            .flat_map(|n| n.inputs.iter().enumerate().map(move |(port, s)| (s.clone(), Target { node: n.id.clone(), port })))
            .filter(|(s, t)| !s.is_empty() && !inside(s) && !covered.contains(t))
            .collect();
        let (lo, hi) = inner_extent(g, &o, &gr.id);
        for (s, t) in fresh {
            match inputs.iter_mut().find(|(src, _)| *src == s) {
                Some((_, i)) => i.targets.push(t),
                None => {
                    let k = inputs.len() as f32;
                    inputs.push((s.clone(), Input { name: s, targets: vec![t], pos: [lo[0] - NODE_W - 100.0, lo[1] + k * (NODE_H + 30.0)] }));
                }
            }
        }
        // Outputs: live inner nodes; then inner nodes used outside.
        let mut outputs: Vec<Output> = gr.outputs.iter().filter(|out| nodes.contains(&out.node) && inside(&out.node)).cloned().collect();
        let used_outside = g.nodes.iter().filter(|n| !inside(&n.id)).flat_map(|n| &n.inputs).filter(|s| !s.is_empty() && inside(s));
        let mut want: Vec<&String> = Vec::new();
        for s in used_outside {
            if !want.contains(&s) {
                want.push(s);
            }
        }
        // A fresh group nothing outside uses yet: its last nodes.
        if want.is_empty() && gr.outputs.is_empty() && gr.inputs.is_empty() {
            let used: HashSet<&str> = g.nodes.iter().filter(|n| inside(&n.id)).flat_map(|n| n.inputs.iter().map(String::as_str)).collect();
            want = g.nodes.iter().filter(|n| inside(&n.id) && !used.contains(n.id.as_str())).map(|n| &n.id).collect();
        }
        for s in want {
            if !outputs.iter().any(|out| out.node == *s) {
                let k = outputs.len() as f32;
                outputs.push(Output { name: s.clone(), node: s.clone(), pos: [hi[0] + 100.0, lo[1] + k * (NODE_H + 30.0)] });
            }
        }
        fixed.push((inputs.into_iter().map(|(_, i)| i).collect::<Vec<_>>(), outputs));
    }
    drop(o);
    for (gr, (inputs, outputs)) in g.groups.iter_mut().zip(fixed) {
        gr.inputs = inputs;
        gr.outputs = outputs;
    }
}

/// The box around what sits directly in `gid` (its level's own coordinates).
fn inner_extent(g: &Graph, o: &HashMap<&str, &str>, gid: &str) -> ([f32; 2], [f32; 2]) {
    let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    let direct = g.nodes.iter().filter(|n| o.get(n.id.as_str()) == Some(&gid)).map(|n| n.bounds());
    let groups = g.groups.iter().filter(|c| c.parent.as_deref() == Some(gid)).map(|c| (c.pos, [c.pos[0] + NODE_W, c.pos[1] + NODE_H]));
    for (a, b) in direct.chain(groups) {
        for k in 0..2 {
            lo[k] = lo[k].min(a[k]);
            hi[k] = hi[k].max(b[k]);
        }
    }
    if !lo[0].is_finite() {
        return ([0.0; 2], [0.0; 2]);
    }
    (lo, hi)
}

/// `ids` (nodes, backdrops, groups) with everything inside the groups
/// among them: (nodes, backdrops, groups), in the graph's order.
pub fn expand(g: &Graph, ids: &[String]) -> (Vec<String>, Vec<String>, Vec<String>) {
    let o = owners(g);
    let groups: Vec<&str> = g.groups.iter().filter(|gr| ids.contains(&gr.id)).map(|gr| gr.id.as_str()).collect();
    let take = |id: &str| ids.iter().any(|i| i == id) || groups.iter().any(|gid| within(&o, id, gid));
    (
        g.nodes.iter().filter(|n| take(&n.id)).map(|n| n.id.clone()).collect(),
        g.backdrops.iter().filter(|b| take(&b.id)).map(|b| b.id.clone()).collect(),
        g.groups.iter().filter(|gr| take(&gr.id)).map(|gr| gr.id.clone()).collect(),
    )
}

/// Whether `id` sits on the top level of a part taken from `g` whose
/// groups are `taken`: its own group (if any) isn't taken.
pub fn top_in(g: &Graph, taken: &[String], id: &str) -> bool {
    level_of(g, id).is_none_or(|p| !taken.iter().any(|t| t == p))
}

/// The groups `taken` from `g`, those not inside another taken one moved
/// to the top level (for an excerpt).
pub fn excerpt(g: &Graph, taken: &[String]) -> Vec<Group> {
    g.groups.iter().filter(|gr| taken.contains(&gr.id)).map(|gr| Group { parent: gr.parent.clone().filter(|p| taken.contains(p)), ..gr.clone() }).collect()
}

/// Add `groups` (from a merged source) to `g`: ids that clash renamed,
/// members and ports following `renamed` (source id → target id, nodes
/// and backdrops), top-level ones moved by `offset`. Their new ids.
pub fn merge(g: &mut Graph, groups: &[Group], renamed: &HashMap<String, String>, offset: [f32; 2]) -> Vec<String> {
    let mut used: HashSet<String> = taken(g).into_iter().map(str::to_string).collect();
    let mut ids: HashMap<String, String> = HashMap::new();
    for gr in groups {
        let mut id = gr.id.clone();
        let mut n = 1;
        while used.contains(&id) {
            id = format!("{}{n}", gr.id.trim_end_matches(|c: char| c.is_ascii_digit()));
            n += 1;
        }
        used.insert(id.clone());
        ids.insert(gr.id.clone(), id);
    }
    let name = |id: &String| renamed.get(id).cloned().unwrap_or_else(|| id.clone());
    let mut added = Vec::new();
    for gr in groups {
        let mut gr = gr.clone();
        gr.id = ids[&gr.id].clone();
        gr.parent = gr.parent.as_ref().and_then(|p| ids.get(p).cloned());
        if gr.parent.is_none() {
            gr.pos = [gr.pos[0] + offset[0], gr.pos[1] + offset[1]];
        }
        gr.nodes = gr.nodes.iter().map(name).collect();
        gr.backdrops = gr.backdrops.iter().map(name).collect();
        gr.inputs.iter_mut().flat_map(|i| &mut i.targets).for_each(|t| t.node = name(&t.node));
        gr.outputs.iter_mut().for_each(|o| o.node = name(&o.node));
        added.push(gr.id.clone());
        g.groups.push(gr);
    }
    normalize(g);
    added
}

/// Put `ids` that sit on the top level into group `level` (None: leave
/// them there): where new nodes, pastes and imports land while a group
/// is open.
pub fn adopt(g: &mut Graph, ids: &[String], level: Option<&str>) {
    let Some(level) = level.filter(|l| g.groups.iter().any(|gr| gr.id == *l)) else { return };
    let top: Vec<String> = ids.iter().filter(|id| level_of(g, id).is_none() && id.as_str() != level).cloned().collect();
    for gr in &mut g.groups {
        if top.contains(&gr.id) {
            gr.parent = Some(level.into());
        }
    }
    let nodes: Vec<String> = top.iter().filter(|id| g.node(id).is_some()).cloned().collect();
    let backdrops: Vec<String> = top.iter().filter(|id| g.backdrop(id).is_some()).cloned().collect();
    if let Some(gr) = g.groups.iter_mut().find(|gr| gr.id == level) {
        gr.nodes.extend(nodes);
        gr.backdrops.extend(backdrops);
    }
    normalize(g);
}

/// What group `gid`'s input `k` is wired to ("" unplugged).
pub fn source(g: &Graph, gid: &str, k: usize) -> Option<String> {
    let t = g.groups.iter().find(|gr| gr.id == gid)?.inputs.get(k)?.targets.first()?;
    g.node(&t.node)?.inputs.get(t.port).cloned()
}

/// Wire `src` into every port group `gid`'s input `k` feeds ("" unplugs
/// them; the port stays). False for no such port, or a source inside it.
pub fn feed(g: &mut Graph, gid: &str, k: usize, src: &str) -> bool {
    let o = owners(g);
    if !src.is_empty() && within(&o, src, gid) {
        return false;
    }
    drop(o);
    let Some(targets) = g.groups.iter().find(|gr| gr.id == gid).and_then(|gr| gr.inputs.get(k)).map(|i| i.targets.clone()) else { return false };
    for t in &targets {
        if let Some(slot) = g.nodes.iter_mut().find(|n| n.id == t.node).and_then(|n| n.inputs.get_mut(t.port)) {
            *slot = src.into();
        }
    }
    normalize(g);
    true
}

/// Make inner port `t` take group `gid`'s input `k` (wired to its source).
pub fn attach(g: &mut Graph, gid: &str, k: usize, t: Target) -> bool {
    let o = owners(g);
    if !within(&o, &t.node, gid) {
        return false;
    }
    drop(o);
    let Some(src) = source(g, gid, k) else { return false };
    let Some(slot) = g.nodes.iter_mut().find(|n| n.id == t.node).and_then(|n| n.inputs.get_mut(t.port)) else { return false };
    *slot = src;
    for gr in &mut g.groups {
        for i in &mut gr.inputs {
            i.targets.retain(|x| *x != t);
        }
    }
    if let Some(i) = g.groups.iter_mut().find(|gr| gr.id == gid).and_then(|gr| gr.inputs.get_mut(k)) {
        i.targets.push(t);
    }
    normalize(g);
    true
}

/// Make group `gid`'s output `k` offer inner node `node`: whatever outside
/// took the old one takes it instead.
pub fn set_output(g: &mut Graph, gid: &str, k: usize, node: &str) -> bool {
    let o = owners(g);
    if !within(&o, node, gid) || g.node(node).is_none() {
        return false;
    }
    let outside: Vec<String> = g.nodes.iter().filter(|n| !within(&o, &n.id, gid)).map(|n| n.id.clone()).collect();
    drop(o);
    let Some(out) = g.groups.iter_mut().find(|gr| gr.id == gid).and_then(|gr| gr.outputs.get_mut(k)) else { return false };
    let old = std::mem::replace(&mut out.node, node.into());
    out.name = node.into();
    for n in g.nodes.iter_mut().filter(|n| outside.contains(&n.id)) {
        for i in &mut n.inputs {
            if *i == old {
                *i = node.into();
            }
        }
    }
    normalize(g);
    true
}

/// Whether `id` names a group.
pub fn is_group(g: &Graph, id: &str) -> bool {
    g.groups.iter().any(|gr| gr.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::{Evaluator, NodeSpec};
    use crate::ops::EvalContext;
    use serde_json::{json, Value};

    fn node(id: &str, op: &str, inputs: &[&str], params: Value, x: f32) -> NodeSpec {
        NodeSpec { id: id.into(), op: op.into(), inputs: inputs.iter().map(|s| s.to_string()).collect(), params, pos: Some([x, 0.0]), disabled: false }
    }

    /// plate → grade → blur → merge(A, B=bg) → out, bg feeding grade's mask too.
    fn comp() -> Graph {
        let mut g = Graph::default();
        g.project.format = crate::image::Size { width: 24, height: 16 };
        g.nodes = vec![
            node("plate", "constant", &[], json!({"color": [0.8, 0.4, 0.2, 1]}), 0.0),
            node("bg", "constant", &[], json!({"color": [0.1, 0.2, 0.6, 1]}), 0.0),
            node("grade", "grade", &["plate"], json!({"multiply": {"keys": [[1, [1, 1, 1]], [5, [2, 1, 0.5]]]}}), 200.0),
            node("blur", "blur", &["grade"], json!({"size": 3}), 400.0),
            node("merge", "merge", &["blur", "bg"], json!({}), 600.0),
            node("out", "grade", &["merge"], json!({"gamma": [1.2, 1.2, 1.2]}), 800.0),
        ];
        g.set_bends("blur", 0, vec![[300.0, 40.0]]);
        g.set_bends("merge", 0, vec![[500.0, 40.0]]);
        g
    }

    fn ids(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    /// Every node's cache key and pixels, at two frames.
    fn renders(g: &Graph) -> Vec<(String, i64, u64, Vec<[f32; 4]>)> {
        let mut out = Vec::new();
        for frame in [1, 5] {
            let ctx = EvalContext { frame, write_outputs: false };
            let images = Evaluator::new().evaluate_all(g, &ctx).unwrap();
            for n in &g.nodes {
                out.push((n.id.clone(), frame, Evaluator::key(g, &n.id, &ctx).unwrap(), images[&n.id].pixels.to_vec()));
            }
        }
        out
    }

    /// The engine sees no groups: grouping, nesting and ungrouping leave
    /// every key and pixel as it was; ungrouping restores the graph.
    #[test]
    fn grouping_changes_no_render_and_ungroups_back_exactly() {
        let flat = comp();
        let before = renders(&flat);
        let mut g = flat.clone();
        let outer = group(&mut g, &ids(&["grade", "blur", "merge"]), "Look").unwrap();
        assert_eq!(renders(&g), before);
        let inner = group(&mut g, &ids(&["grade", "blur"]), "Soft").unwrap();
        assert_ne!(inner, outer);
        assert_eq!(level_of(&g, &inner), Some(outer.as_str()));
        assert_eq!(level_of(&g, "grade"), Some(inner.as_str()));
        assert_eq!(level_of(&g, "merge"), Some(outer.as_str()));
        assert_eq!(renders(&g), before);
        let back: Graph = g.to_json().parse().unwrap();
        assert_eq!(back, g, "saved and loaded");
        assert_eq!(renders(&back), before);
        ungroup(&mut g, &inner).unwrap();
        ungroup(&mut g, &outer).unwrap();
        assert!(g.groups.is_empty());
        assert_eq!(g.nodes, flat.nodes, "positions back exactly");
        // Bends of wires that crossed a boundary are gone; inner ones stay.
        assert_eq!(g.bends_of("blur", 0), &[[300.0, 40.0]]);
        assert_eq!(renders(&g), before);
    }

    /// Ports: one input per outside source (feeding every port it fed),
    /// an output per inner node used outside; a port survives being
    /// unplugged; a moved group ungroups where it was put.
    #[test]
    fn ports_follow_the_wires_crossing_the_boundary() {
        let mut g = comp();
        g.nodes[2].inputs = vec!["plate".into(), "plate".into()]; // grade's mask from plate too
        let gid = group(&mut g, &ids(&["grade", "blur"]), "").unwrap();
        let gr = g.groups[0].clone();
        assert_eq!(gr.inputs.len(), 1);
        assert_eq!(gr.inputs[0].targets, vec![Target { node: "grade".into(), port: 0 }, Target { node: "grade".into(), port: 1 }]);
        assert_eq!(gr.outputs.iter().map(|o| o.node.as_str()).collect::<Vec<_>>(), ["blur"]);
        // Unplugged outside: the port stays, ready to rewire both.
        for i in &mut g.nodes[2].inputs {
            i.clear();
        }
        normalize(&mut g);
        assert_eq!(g.groups[0].inputs.len(), 1);
        assert_eq!(g.groups[0].inputs[0].targets.len(), 2);
        // Rewired from inside: blur no longer takes grade… (a new source
        // from outside makes its own port).
        g.nodes[3].inputs[0] = "bg".into();
        normalize(&mut g);
        let srcs: Vec<Vec<&str>> = g.groups[0].inputs.iter().map(|i| i.targets.iter().map(|t| t.node.as_str()).collect()).collect();
        assert_eq!(srcs, [vec!["grade", "grade"], vec!["blur"]]);
        // One target rewired to another outside node: split off.
        g.nodes[2].inputs = vec!["plate".into(), "bg".into()];
        normalize(&mut g);
        assert_eq!(g.groups[0].inputs.len(), 2, "bg feeds blur and grade's mask: one port");
        // Renamed and deleted nodes follow.
        let mut h = g.clone();
        for n in &mut h.nodes {
            for id in std::iter::once(&mut n.id).chain(&mut n.inputs) {
                if id == "blur" {
                    *id = "soft".into();
                }
            }
        }
        rename(&mut h, "blur", "soft");
        assert!(h.groups[0].nodes.contains(&"soft".to_string()) && h.groups[0].outputs[0].node == "soft");
        h.nodes.retain(|n| n.id != "grade");
        normalize(&mut h);
        assert_eq!(h.groups[0].nodes, ["soft"]);
        // Moved, then ungrouped: lands where the box was.
        g.groups[0].pos[0] += 1000.0;
        let x = g.node("grade").unwrap().pos.unwrap()[0];
        ungroup(&mut g, &gid).unwrap();
        assert_eq!(g.node("grade").unwrap().pos.unwrap()[0], x + 1000.0);
    }

    /// Bad requests are refused and change nothing; deleting a group
    /// takes its insides and cuts wires out of them.
    #[test]
    fn refusals_and_delete() {
        let mut g = comp();
        let flat = g.clone();
        assert!(group(&mut g, &[], "").is_err());
        assert!(group(&mut g, &ids(&["nope"]), "").is_err());
        let gid = group(&mut g, &ids(&["grade", "blur"]), "").unwrap();
        assert!(group(&mut g, &ids(&["grade", "merge"]), "").is_err(), "two levels");
        assert!(ungroup(&mut g, "nope").is_err());
        let outer = group(&mut g, &[gid.clone(), "merge".into()], "").unwrap();
        let (n, _, gs) = descendants(&g, &outer);
        assert_eq!((n, gs), (ids(&["grade", "blur", "merge"]), vec![gid.clone()]));
        delete(&mut g, &outer);
        assert!(g.groups.is_empty() && g.node("blur").is_none() && g.node("merge").is_none());
        assert_eq!(g.node("out").unwrap().inputs, [""]);
        assert_eq!(g.nodes.len(), flat.nodes.len() - 3);
    }

    /// A broken file (lost parent, a cycle, a node in two groups, dead ids)
    /// loads into something sane.
    #[test]
    fn normalize_repairs_bad_files() {
        let mut g = comp();
        let gr = |id: &str, parent: Option<&str>, nodes: &[&str]| Group { id: id.into(), title: String::new(), pos: [0.0; 2], parent: parent.map(Into::into), nodes: ids(nodes), backdrops: vec![], inputs: vec![], outputs: vec![] };
        g.groups = vec![gr("a", Some("b"), &["grade", "gone"]), gr("b", Some("a"), &["grade", "blur"]), gr("c", Some("lost"), &[])];
        normalize(&mut g);
        assert!(g.groups.iter().any(|x| x.parent.is_none() && x.id != "c"), "cycle broken");
        assert_eq!(g.groups[2].parent, None);
        assert_eq!(g.groups[0].nodes, ["grade"]);
        assert_eq!(g.groups[1].nodes, ["blur"]);
        assert_eq!(renders(&g), renders(&comp()));
    }

    /// Copy / paste and import: a copied group brings its insides (nested
    /// groups too); pasted, clashing ids are renamed and membership,
    /// ports and parents follow; only the top level moves to the paste
    /// point; nodes copied from inside a group paste loose.
    #[test]
    fn groups_copy_paste_and_import() {
        use crate::graph_merge::{merge, Merge, Place};
        let mut g = comp();
        let inner = group(&mut g, &ids(&["grade", "blur"]), "Soft").unwrap();
        let outer = group(&mut g, &[inner.clone(), "merge".into()], "Look").unwrap();
        let clip = crate::templates::excerpt(&g, None, std::slice::from_ref(&outer), &[]);
        assert_eq!(clip.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["grade", "blur", "merge"]);
        assert_eq!(clip.groups.len(), 2);
        assert_eq!(clip.groups.iter().find(|x| x.id == outer).unwrap().parent, None);
        let clip: Graph = clip.to_json().parse().unwrap();
        let before = g.clone();
        let added = merge(&mut g, &clip, &Merge { only: None, place: Place::At([5000.0, 0.0]) });
        assert_eq!(added.groups.len(), 2);
        assert!(added.groups.iter().all(|id| !before.groups.iter().any(|x| x.id == *id)), "fresh group ids");
        let new_outer = g.groups.iter().find(|x| added.groups.contains(&x.id) && x.parent.is_none()).unwrap().clone();
        let new_inner = g.groups.iter().find(|x| added.groups.contains(&x.id) && x.parent.is_some()).unwrap().clone();
        assert_eq!(new_inner.parent.as_ref(), Some(&new_outer.id));
        let grade2 = &added.renamed["grade"];
        assert!(new_inner.nodes.contains(grade2) && new_outer.nodes.contains(&added.renamed["merge"]));
        assert_eq!(new_inner.inputs.iter().flat_map(|i| &i.targets).map(|t| t.node.as_str()).collect::<Vec<_>>(), [grade2.as_str()]);
        // The group box went to the paste point; inner nodes kept their coordinates.
        assert_eq!(new_outer.pos[0], 5000.0);
        assert_eq!(g.node(grade2).unwrap().pos, before.node("grade").unwrap().pos);
        assert_eq!(g.groups.iter().filter(|x| before.groups.contains(x)).count(), 2, "the originals untouched");
        // Copied from inside a group: loose nodes, placed at the point.
        let loose = crate::templates::excerpt(&g, None, &ids(&["blur"]), &[]);
        assert!(loose.groups.is_empty());
        let mut h = Graph::default();
        merge(&mut h, &loose, &Merge { only: None, place: Place::At([7.0, 9.0]) });
        assert_eq!(h.nodes[0].pos, Some([7.0, 9.0]));
        // Import with `only` naming a group takes its insides.
        let mut k = Graph::default();
        let added = merge(&mut k, &before, &Merge { only: Some(vec![inner.clone()]), place: Place::Beside });
        assert_eq!((added.nodes, added.groups.len()), (ids(&["grade", "blur"]), 1));
        assert_eq!(k.groups[0].parent, None);
        // Adopted into an open group.
        let mut m = comp();
        let gid = group(&mut m, &ids(&["blur"]), "").unwrap();
        adopt(&mut m, &ids(&["plate"]), Some(&gid));
        assert_eq!(level_of(&m, "plate"), Some(gid.as_str()));
    }

    /// Editing ports: feed rewires every port an input feeds (or unplugs
    /// them, the port kept); attach adds an inner port to an input; an
    /// output offered from another node takes its outside consumers along.
    #[test]
    fn ports_are_fed_attached_and_reassigned() {
        let mut g = comp();
        g.nodes[2].inputs = vec!["plate".into(), "plate".into()];
        let gid = group(&mut g, &ids(&["grade", "blur"]), "").unwrap();
        assert!(feed(&mut g, &gid, 0, "bg"));
        assert_eq!(g.node("grade").unwrap().inputs, ["bg", "bg"]);
        assert!(!feed(&mut g, &gid, 0, "blur"), "not from inside");
        assert!(feed(&mut g, &gid, 0, ""));
        assert_eq!((g.groups[0].inputs.len(), source(&g, &gid, 0)), (1, Some(String::new())));
        assert!(feed(&mut g, &gid, 0, "plate"));
        // blur takes the input too (not grade any more).
        assert!(attach(&mut g, &gid, 0, Target { node: "blur".into(), port: 0 }));
        assert_eq!(g.node("blur").unwrap().inputs[0], "plate");
        assert_eq!(g.groups[0].inputs[0].targets.len(), 3);
        assert!(!attach(&mut g, &gid, 0, Target { node: "merge".into(), port: 0 }), "outside");
        // Output: grade instead of blur; merge follows.
        assert!(set_output(&mut g, &gid, 0, "grade"));
        assert_eq!(g.node("merge").unwrap().inputs[0], "grade");
        assert_eq!(g.groups[0].outputs.iter().map(|o| o.node.as_str()).collect::<Vec<_>>(), ["grade"]);
        assert!(!set_output(&mut g, &gid, 0, "out"), "outside");
    }

    /// Old projects: every example loads with no groups and saves as
    /// before: no "groups" field, and it reads back as the file did.
    #[test]
    fn old_projects_round_trip_unchanged() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
        let mut n = 0;
        for e in std::fs::read_dir(&dir).unwrap() {
            let path = e.unwrap().path();
            // The user's own untracked comp stays unread.
            if path.extension().is_none_or(|x| x != "json") || path.file_name().is_some_and(|f| f == "Pond-Martian-Comp.json") {
                continue;
            }
            let g = Graph::from_file(&path).unwrap();
            assert!(g.groups.is_empty());
            let again = g.to_json_at(Some(&path));
            assert!(!again.contains("\"groups\""), "{}", path.display());
            let reload: Graph = again.parse().unwrap();
            let text = std::fs::read_to_string(&path).unwrap();
            assert_eq!(reload, text.parse::<Graph>().unwrap(), "{}", path.display());
            n += 1;
        }
        assert!(n >= 10, "{n} examples");
    }
}

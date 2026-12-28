//! `[bracket]`: its rounds from data, who plays who, and where each match goes.

use std::borrow::Cow;
use std::collections::HashMap;

use serde_json::Value;

use super::{Builder, Element, Node, Prop, Slot, resolve};
use crate::catalog;
use crate::eval::{self, MAX_ITEMS};

/// `aScore` → `a-score`.
fn kebab(key: &str) -> Cow<'_, str> {
    if !key.bytes().any(|c| c.is_ascii_uppercase()) {
        return Cow::Borrowed(key);
    }
    let mut out = String::with_capacity(key.len() + 2);
    for c in key.chars() {
        if c.is_ascii_uppercase() {
            out.push('-');
        }
        out.push(c.to_ascii_lowercase());
    }
    Cow::Owned(out)
}

/// The keys of a match, without copying those of the data.
fn fields(item: Cow<'_, Value>) -> Vec<(Cow<'_, str>, Cow<'_, Value>)> {
    match item {
        Cow::Borrowed(Value::Object(map)) => map
            .iter()
            .map(|(key, value)| (kebab(key), Cow::Borrowed(value)))
            .collect(),
        Cow::Owned(Value::Object(map)) => map
            .into_iter()
            .map(|(key, value)| (Cow::Owned(kebab(&key).into_owned()), Cow::Owned(value)))
            .collect(),
        _ => Vec::new(),
    }
}

/// `W3` → the winner of match 3; `L3` → its loser.
fn source(text: &str) -> Option<(bool, &str)> {
    let text = text.trim();
    let winner = match text.as_bytes().first()? {
        b'W' | b'w' => true,
        b'L' | b'l' => false,
        _ => return None,
    };
    let number = text[1..].trim_start_matches([' ', '#']);
    (!number.is_empty()).then_some((winner, number))
}

/// What a match says of the others, while they are connected.
#[derive(Default)]
struct Match {
    node: usize,
    number: String,
    /// The numbers it leads to: its winner, its loser.
    to: [Option<String>; 2],
    /// Who plays it, from other matches: is it their winner, and their number.
    from: [Option<(bool, String)>; 2],
    known: [bool; 2],
}

impl<'a> Builder<'a> {
    /// The value of a prop of the element being built, taken from it.
    pub(super) fn take_prop(&mut self, start: usize, name: &str) -> Option<Prop<'a>> {
        let at = self.props[start..].iter().position(|(key, _)| *key == name)?;
        Some(self.props.remove(start + at).1)
    }

    /// The rounds of `matches=`, each a `[round]` with its `[matchup]`s.
    pub(super) fn rounds(&mut self, matches: Cow<'a, Value>, label: &str) {
        let items: Vec<Cow<'a, Value>> = match matches {
            Cow::Borrowed(value) => value.as_array().map_or_else(Vec::new, |items| {
                items.iter().take(MAX_ITEMS).map(Cow::Borrowed).collect()
            }),
            Cow::Owned(Value::Array(items)) => items.into_iter().take(MAX_ITEMS).map(Cow::Owned).collect(),
            Cow::Owned(_) => Vec::new(),
        };
        let (Some(round), Some(matchup)) = (catalog::get("round"), catalog::get("matchup")) else {
            return;
        };
        let mut places: HashMap<(String, String), usize> = HashMap::new();
        let mut rounds = Vec::new();
        for item in items {
            let fields = fields(item);
            if fields.is_empty() {
                continue;
            }
            let text = |name: &str| {
                fields
                    .iter()
                    .find(|(key, _)| key == name)
                    .map(|(_, value)| eval::text_of(value))
                    .unwrap_or_default()
            };
            let key = (text("side"), text("round"));
            let place = *places.entry(key.clone()).or_insert_with(|| {
                rounds.push((key, Vec::new()));
                rounds.len() - 1
            });
            rounds[place].1.push(fields);
        }
        for ((side, title), matches) in rounds {
            let index = self.nodes.len();
            let start = self.props.len();
            if !title.is_empty() {
                let number = title.bytes().all(|c| c.is_ascii_digit());
                let title = if number {
                    label.replace("{number}", &title)
                } else {
                    title
                };
                self.props.push(("title", Prop::Text(Cow::Owned(title))));
            }
            let side = Cow::Owned(Value::String(side));
            self.props.extend(resolve::data_prop(round, "side", side));
            self.push_element(round, start);
            for fields in matches {
                let start = self.props.len();
                for (key, value) in fields {
                    // `id` is the one of the data; the rest is not for data to say.
                    if value.is_null() || matches!(&*key, "id" | "class" | "style" | "round" | "side") {
                        continue;
                    }
                    if let Some(prop) = resolve::data_prop(matchup, &key, value)
                        && !self.props[start..].iter().any(|(name, _)| *name == prop.0)
                    {
                        self.props.push(prop);
                    }
                }
                self.push_element(matchup, start);
            }
            self.end_element(index);
        }
    }

    /// Follows `winner-to`, `loser-to` and the `W3` of `a-from`: each match
    /// says the same whichever of them is written, and who is not known yet
    /// has the text of where it comes from.
    pub(super) fn connect(&mut self, bracket: usize, winner_label: &str, loser_label: &str) {
        let mut matches: Vec<Match> = Vec::new();
        for (node, slot) in self.nodes.iter().enumerate().skip(bracket + 1) {
            let Slot::Element { component, props, .. } = slot else {
                continue;
            };
            if component.name != "matchup" {
                continue;
            }
            let props = &self.props[props.0 as usize..props.1 as usize];
            let text = |name: &str| {
                let (_, prop) = props.iter().find(|(key, _)| *key == name)?;
                prop.as_str().map(str::trim).filter(|text| !text.is_empty())
            };
            let number_of = |name: &str| text(name).map(|text| text.trim_start_matches('#').to_owned());
            let from = |name: &str| {
                text(name)
                    .and_then(source)
                    .map(|(winner, number)| (winner, number.to_owned()))
            };
            matches.push(Match {
                node,
                number: number_of("number").unwrap_or_default(),
                to: [number_of("winner-to"), number_of("loser-to")],
                from: [from("a-from"), from("b-from")],
                known: [text("a").is_some(), text("b").is_some()],
            });
        }
        // Without a number, it is the one of its place.
        for (i, one) in matches.iter_mut().enumerate() {
            if one.number.is_empty() {
                one.number = (i + 1).to_string();
            }
        }
        let mut places: HashMap<String, usize> = HashMap::new();
        for (i, one) in matches.iter().enumerate() {
            places.entry(one.number.clone()).or_insert(i);
        }
        // `Women's`, `Last year`: a text, not a match.
        for one in &mut matches {
            for from in &mut one.from {
                if from.as_ref().is_some_and(|(_, number)| !places.contains_key(number)) {
                    *from = None;
                }
            }
        }
        if !matches
            .iter()
            .any(|one| one.to.iter().any(Option::is_some) || one.from.iter().any(Option::is_some))
        {
            return;
        }
        for i in 0..matches.len() {
            for side in 0..2 {
                if let Some((winner, number)) = matches[i].from[side].clone() {
                    let to = matches[i].number.clone();
                    matches[places[&number]].to[usize::from(!winner)].get_or_insert(to);
                }
            }
        }
        // Who comes to each match without saying to which side.
        let mut coming: Vec<Vec<(bool, String)>> = vec![Vec::new(); matches.len()];
        for one in &matches {
            for (to, winner) in one.to.iter().zip([true, false]) {
                let Some(&target) = to.as_ref().and_then(|to| places.get(to)) else {
                    continue;
                };
                let who = Some((winner, one.number.clone()));
                if !matches[target].from.contains(&who) {
                    coming[target].extend(who);
                }
            }
        }
        for (one, coming) in matches.iter_mut().zip(coming) {
            let free: Vec<usize> = (0..2).filter(|&side| one.from[side].is_none()).collect();
            let places: Vec<usize> = if coming.len() < free.len() {
                // One of them comes from nowhere: the one that is known.
                free.into_iter().filter(|&side| !one.known[side]).collect()
            } else {
                free
            };
            for (side, who) in places.into_iter().zip(coming) {
                one.from[side] = Some(who);
            }
        }
        for one in matches {
            let mut set: Vec<(&'static str, String)> = vec![("number", one.number)];
            let label = |(winner, number): (bool, String)| {
                let label = if winner { winner_label } else { loser_label };
                label.replace("{number}", &number)
            };
            let [a, b] = one.from;
            let [winner, loser] = one.to;
            set.extend(a.map(|from| ("a-from", label(from))));
            set.extend(b.map(|from| ("b-from", label(from))));
            set.extend(winner.map(|to| ("winner-to", to)));
            set.extend(loser.map(|to| ("loser-to", to)));
            self.set_props(one.node, set);
        }
    }

    /// Changes the props of an element that is already in the tree.
    fn set_props(&mut self, node: usize, set: Vec<(&'static str, String)>) {
        let Slot::Element { props, .. } = &self.nodes[node] else {
            return;
        };
        let start = self.props.len();
        let own = self.props[props.0 as usize..props.1 as usize].to_vec();
        self.props.extend(own);
        for (name, value) in set {
            let value = Prop::Text(Cow::Owned(value));
            match self.props[start..].iter_mut().find(|(key, _)| *key == name) {
                Some(prop) => prop.1 = value,
                None => self.props.push((name, value)),
            }
        }
        let end = self.props.len();
        if let Slot::Element { props, .. } = &mut self.nodes[node] {
            *props = (start as u32, end as u32);
        }
    }
}

/// Where everything in a `[bracket]` goes, in columns and in rows of one
/// match, from the top left.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub columns: f64,
    pub rows: f64,
    /// Of each `[round]`: its column, and the top of its title.
    pub rounds: Vec<(f64, f64)>,
    pub matches: Vec<Place>,
    /// From the match of a winner to the next one, by their place in `matches`.
    pub lines: Vec<(usize, usize)>,
}

/// Where a match is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    /// Its `[round]`, and which of what is in it.
    pub round: usize,
    pub child: usize,
    pub column: f64,
    /// Of its middle.
    pub row: f64,
}

/// Height of the titles of the rounds, in rows.
pub const TITLE: f64 = 0.4;

/// The `[round]`s of a `[bracket]`.
pub fn rounds<'t, 'a>(bracket: &Element<'t, 'a>) -> impl Iterator<Item = Element<'t, 'a>> {
    bracket.children().filter_map(|node| match node {
        Node::Element(round) if round.name == "round" => Some(round),
        _ => None,
    })
}

/// What has a place in a `[round]`: all but spaces and line breaks.
pub fn in_round<'t, 'a>(round: &Element<'t, 'a>) -> impl Iterator<Item = Node<'t, 'a>> {
    round.children().filter(|node| match node {
        Node::Text(text) => !text.trim().is_empty(),
        Node::Break => false,
        _ => true,
    })
}

/// Places each match beside those that lead to it.
pub fn layout(bracket: &Element<'_, '_>) -> Layout {
    let mut layout = Layout::default();
    // The matches of each round, and the rounds of each part of the bracket.
    let mut columns: Vec<Vec<usize>> = Vec::new();
    let mut parts: [Vec<usize>; 3] = Default::default();
    let mut titled = false;
    let mut numbers: HashMap<&str, usize> = HashMap::new();
    let mut targets: Vec<Option<&str>> = Vec::new();
    for (i, round) in rounds(bracket).enumerate() {
        titled |= round.text("title").is_some_and(|title| !title.is_empty());
        parts[match round.text("side") {
            Some("lower") => 1,
            Some("final") => 2,
            _ => 0,
        }]
        .push(i);
        let mut column = Vec::new();
        for (child, node) in in_round(&round).enumerate() {
            let at = layout.matches.len();
            column.push(at);
            layout.matches.push(Place {
                round: i,
                child,
                ..Place::default()
            });
            let element = match &node {
                Node::Element(element) if element.name == "matchup" => Some(element),
                _ => None,
            };
            if let Some(number) = element.and_then(|element| element.text("number")) {
                numbers.entry(number.trim_start_matches('#')).or_insert(at);
            }
            targets.push(element.and_then(|element| element.text("winner-to")));
        }
        columns.push(column);
    }
    let explicit = targets.iter().any(Option::is_some);
    // Which column of its part each round is in.
    let [upper, lower, last] = &parts;
    let before_last = upper.len().max(lower.len());
    let mut place = vec![0; columns.len()];
    for (first, part) in [(0, upper), (0, lower), (before_last, last)] {
        for (i, &round) in part.iter().enumerate() {
            place[round] = first + i;
        }
    }
    for one in &mut layout.matches {
        one.column = place[one.round] as f64;
    }
    if explicit {
        for (from, to) in targets.iter().enumerate() {
            if let Some(&to) = to.and_then(|to| numbers.get(to))
                && layout.matches[to].column > layout.matches[from].column
            {
                layout.lines.push((from, to));
            }
        }
    } else {
        for part in [upper, lower, last] {
            for pair in part.windows(2) {
                infer(&columns[pair[0]], &columns[pair[1]], &mut layout.lines);
            }
        }
        if let Some(&first) = last.first() {
            let ends: Vec<usize> = [upper, lower]
                .iter()
                .filter_map(|part| part.last())
                .flat_map(|&round| columns[round].iter().copied())
                .collect();
            infer(&ends, &columns[first], &mut layout.lines);
        }
    }
    let mut feeders: Vec<Vec<usize>> = vec![Vec::new(); layout.matches.len()];
    for &(from, to) in &layout.lines {
        feeders[to].push(from);
    }
    let title = if titled { TITLE } else { 0.0 };
    layout.rounds = place.iter().map(|&column| (column as f64, 0.0)).collect();
    let mut top = 0.0;
    for part in [upper, lower] {
        if part.is_empty() {
            continue;
        }
        let rows = rows(part, &columns, &feeders, &mut layout.matches);
        for &round in part {
            layout.rounds[round].1 = top;
            for &one in &columns[round] {
                layout.matches[one].row += top + title + 0.5;
            }
        }
        top += title + rows;
    }
    let middle = f64::midpoint(top, title);
    for &round in last {
        let mut row = f64::NEG_INFINITY;
        for (i, &one) in columns[round].iter().enumerate() {
            let near = match feeders[one].as_slice() {
                [] if i == 0 => middle.max(title + 0.5),
                [] => row + 1.0,
                from => from.iter().map(|&from| layout.matches[from].row).sum::<f64>() / from.len() as f64,
            };
            row = near.max(row + 1.0);
            layout.matches[one].row = row;
        }
        if let Some(&first) = columns[round].first() {
            layout.rounds[round].1 = (layout.matches[first].row - 0.5 - title).max(0.0);
        }
        top = top.max(row + 0.5);
    }
    layout.columns = (before_last + last.len()) as f64;
    layout.rows = top;
    layout
}

/// The lines between two rounds, when their sizes tell: half, or the same.
fn infer(from: &[usize], to: &[usize], lines: &mut Vec<(usize, usize)>) {
    let each = if from.len() == to.len() * 2 {
        2
    } else if from.len() == to.len() {
        1
    } else {
        return;
    };
    lines.extend(from.iter().enumerate().map(|(i, &from)| (from, to[i / each])));
}

/// Gives a row to each match of a part, from 0, and returns how many there
/// are: a match goes in the middle of those that lead to it.
fn rows(part: &[usize], columns: &[Vec<usize>], feeders: &[Vec<usize>], matches: &mut [Place]) -> f64 {
    let mut done = vec![false; matches.len()];
    let mut next = 0.0;
    // Those that come from the other part have no place in this one.
    let mut inside = vec![false; matches.len()];
    for &round in part {
        for &one in &columns[round] {
            inside[one] = true;
        }
    }
    let from = |one: usize| -> Vec<usize> { feeders[one].iter().copied().filter(|&from| inside[from]).collect() };
    for (at, &round) in part.iter().enumerate().rev() {
        let mut lowest: Option<f64> = None;
        for &root in &columns[round] {
            if !done[root] {
                // A match alone in a late round (for the third place) goes under the one before.
                if at > 0
                    && from(root).is_empty()
                    && let Some(lowest) = lowest
                {
                    matches[root].row = lowest + 1.0;
                    done[root] = true;
                    next = f64::max(next, lowest + 2.0);
                } else {
                    // Without recursion: there may be many rounds.
                    let mut stack = vec![(root, false)];
                    while let Some((one, ready)) = stack.pop() {
                        if done[one] {
                            continue;
                        }
                        let from = from(one);
                        if ready || from.is_empty() {
                            done[one] = true;
                            matches[one].row = if from.is_empty() {
                                next += 1.0;
                                next - 1.0
                            } else {
                                from.iter().map(|&from| matches[from].row).sum::<f64>() / from.len() as f64
                            };
                        } else {
                            stack.push((one, true));
                            stack.extend(from.into_iter().rev().map(|from| (from, false)));
                        }
                    }
                }
            }
            lowest = Some(lowest.map_or(matches[root].row, |lowest| lowest.max(matches[root].row)));
        }
    }
    next
}

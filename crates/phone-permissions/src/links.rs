//! Evidence for a link starts in one raw list and ends at two displayed rows.

use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value, value::RawValue};

use crate::{
    join::{Copy, Group, HolderGroup},
    json::{Member, Members},
    rows::RowKey,
};

pub(crate) fn checked(rows: &[&RawValue]) -> HashMap<String, String> {
    // Also take the slow path for an escaped member name.
    if !rows.iter().any(|row| {
        let json = row.get();
        json.contains("ends_with_row") || json.contains("\\u")
    }) {
        return HashMap::new();
    }

    let mut ids = HashMap::new();
    let mut evidence = HashMap::new();
    for (index, row) in rows.iter().enumerate() {
        let Some(row) = Members::of(row) else {
            continue;
        };
        // Even a row that won't display, or has two `id` members, can name the target.
        for id in row
            .values("id")
            .filter_map(|raw| serde_json::from_str::<String>(raw.get()).ok())
        {
            ids.entry(id)
                .and_modify(|at| *at = None)
                .or_insert(Some(index));
        }
        if let Some((id, holder, parent)) = evidence_of(&row) {
            evidence.insert(index, (id, holder, parent));
        }
    }

    let mut links = HashMap::new();
    for (index, (id, holder, parent)) in &evidence {
        let Some(parent) = parent.as_ref().filter(|parent| *parent != id) else {
            continue;
        };
        if ids.get(id) != Some(&Some(*index)) {
            continue;
        }
        let target = ids
            .get(parent)
            .and_then(|at| *at)
            .and_then(|at| evidence.get(&at));
        if let Some((_, other, None)) = target
            && holder == other
        {
            links.insert(id.clone(), parent.clone());
        }
    }
    links
}

fn evidence_of(row: &Members<'_>) -> Option<(String, Value, Option<String>)> {
    if row.has("effect") {
        return None;
    }
    let id = row.text("id")?;
    let parent = match row.get("ends_with_row") {
        Member::Absent => None,
        _ => Some(row.text("ends_with_row")?),
    };
    let Member::Value(raw) = row.get("holder") else {
        return None;
    };
    let holder = checked_value(raw, 0)?;
    holder.as_object()?.get("kind")?.as_str()?;
    Some((id, holder, parent))
}

/// Compare object values, not the spelling or order of their members. Duplicate names
/// at any depth make the meaning uncertain; parsing straight to `Value` would hide them.
fn checked_value(raw: &RawValue, depth: u8) -> Option<Value> {
    if depth == 128 {
        return None;
    }
    match raw.get().as_bytes().first()? {
        b'{' => {
            let mut object = Map::new();
            for (name, value) in Members::of(raw)?.entries() {
                if object.contains_key(&name) {
                    return None;
                }
                object.insert(name, checked_value(value, depth + 1)?);
            }
            Some(Value::Object(object))
        }
        b'[' => {
            let items: Vec<&RawValue> = serde_json::from_str(raw.get()).ok()?;
            items
                .into_iter()
                .map(|value| checked_value(value, depth + 1))
                .collect()
        }
        _ => serde_json::from_str(raw.get()).ok(),
    }
}

type RowOn<'a> = (usize, &'a str, &'a str);
type At = (usize, usize);

#[derive(Debug, Default)]
pub(crate) struct Displayed {
    parents: HashMap<RowKey, (At, RowKey)>,
}

impl Displayed {
    pub(crate) fn new(holders: &[HolderGroup]) -> Self {
        let mut targets: HashMap<RowOn<'_>, Option<At>> = (holders.iter())
            .flat_map(|holder| &holder.groups)
            .flat_map(|group| &group.copies)
            .filter_map(|copy| Some((parent_on(copy)?, None)))
            .collect();
        if targets.is_empty() {
            return Self::default();
        }

        let groups = || {
            holders.iter().enumerate().flat_map(|(at, holder)| {
                holder
                    .groups
                    .iter()
                    .enumerate()
                    .map(move |(index, group)| ((at, index), group))
            })
        };
        let mut keys = HashSet::new();
        let mut duplicate_keys = HashSet::new();
        for (at, group) in groups() {
            if !keys.insert(&group.key) {
                duplicate_keys.insert(&group.key);
            }
            for copy in &group.copies {
                if let Some(on) = row_on(copy)
                    && let Some(place) = targets.get_mut(&on)
                {
                    *place = Some(at);
                }
            }
        }

        let mut parents = HashMap::new();
        for (at, group) in groups() {
            let parent_of = |copy| *targets.get(&parent_on(copy)?)?;
            let Some(parent) = parent_of(&group.copies[0]) else {
                continue;
            };
            if at.0 != parent.0 || at == parent || duplicate_keys.contains(&group.key) {
                continue;
            }
            let above = &holders[parent.0].groups[parent.1];
            let parent_key = &above.key;
            // Within one list a parent never has a parent. Another computer's copy of it can have one.
            let is_a_child = (above.copies.iter()).any(|copy| copy.row.ends_with_row.is_some());
            if !is_a_child
                && !duplicate_keys.contains(parent_key)
                && group.copies[1..]
                    .iter()
                    .all(|copy| parent_of(copy) == Some(parent))
            {
                parents.insert(group.key.clone(), (at, parent_key.clone()));
            }
        }
        Self { parents }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.parents.is_empty()
    }

    pub(crate) fn parent<'a>(
        &'a self,
        holders: &'a [HolderGroup],
        child: &RowKey,
    ) -> Option<(&'a Group, &'a RowKey)> {
        let ((holder, group), parent) = self.parents.get(child)?;
        Some((&holders[*holder].groups[*group], parent))
    }
}

/// The permissions among these that end with `parent` on some of the computers in `lanes`, each with its copies there, in
/// the order of `groups`. Each copy counts by itself: a permission can be linked on one computer and not on another.
pub(crate) fn ending_with<'a>(
    groups: &'a [Group],
    parent: &Group,
    lanes: &[usize],
) -> Vec<(&'a Group, Vec<&'a Copy>)> {
    let on: HashSet<RowOn<'_>> = (parent.copies.iter())
        .filter(|copy| lanes.contains(&copy.lane))
        .filter_map(row_on)
        .collect();
    let ends = |copy: &&Copy| parent_on(copy).is_some_and(|parent| on.contains(&parent));
    groups
        .iter()
        .map(|group| (group, group.copies.iter().filter(ends).collect::<Vec<_>>()))
        .filter(|(_, copies)| !copies.is_empty())
        .collect()
}

/// The row that this copy ends with, on its own computer and in its own module.
fn parent_on(copy: &Copy) -> Option<RowOn<'_>> {
    let (lane, module, _) = row_on(copy)?;
    Some((lane, module, copy.row.ends_with_row.as_deref()?))
}

fn row_on(copy: &Copy) -> Option<RowOn<'_>> {
    (copy.carried.is_none() && !copy.row.ambiguous && copy.row.kept.is_none()).then_some((
        copy.lane,
        &copy.module.id,
        &copy.row.id,
    ))
}

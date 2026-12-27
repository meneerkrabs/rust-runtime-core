//! Opt-in synchronization of timestamped rows and explicit tombstones.
/// Advance even when the clock stalls or moves backwards. At the numeric
/// ceiling no newer stamp can be represented; ties remain local.
pub fn next_stamp(now: i64, previous: i64) -> i64 {
    now.max(previous.saturating_add(1))
}

/// Send one snapshot, then merge only the returned changes. Disabled rounds
/// return the default outcome. Keep transactions inside the individual callbacks.
pub fn round<R, O: Default, E>(
    enabled: bool,
    snapshot: impl FnOnce() -> Result<Vec<R>, E>,
    push: impl FnOnce(&[R]) -> Result<Vec<R>, E>,
    merge: impl FnOnce(Vec<R>) -> Result<O, E>,
) -> Result<O, E> {
    if !enabled {
        return Ok(O::default());
    }
    let local = snapshot()?;
    let remote = push(&local)?;
    merge(remote)
}
/// Preserve every row, sorting by descending stamp then ascending identifier.
pub fn order<R>(records: &mut [R], fields: impl Fn(&R) -> (i64, &str)) {
    records.sort_by(|a, b| {
        let (ta, ia) = fields(a);
        let (tb, ib) = fields(b);
        tb.cmp(&ta).then(ia.cmp(ib))
    });
}
#[derive(Debug, PartialEq, Eq)]
pub struct Change<'a> {
    pub id: &'a str,
    updated: i64,
    deleted: bool,
    created: i64,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Keep,
    /// Write the tombstone even if there was no live row to remove.
    Delete {
        removed: bool,
    },
    /// Clear a previous tombstone before writing the live row.
    Upsert {
        added: bool,
        created: i64,
    },
}
impl<'a> Change<'a> {
    /// Reject empty identifiers and nonpositive stamps before any lookup.
    pub fn new(id: &'a str, updated: i64, deleted: bool, created: i64) -> Option<Self> {
        let id = id.trim();
        if id.is_empty() || updated <= 0 {
            return None;
        }
        Some(Self {
            id,
            updated,
            deleted,
            created,
        })
    }
    /// Compare against both local versions inside the caller's write transaction.
    pub fn resolve(&self, live: Option<i64>, tomb: Option<i64>) -> Action {
        let local = live.max(tomb);
        if local.is_some_and(|stamp| self.updated <= stamp) {
            return Action::Keep;
        }
        if self.deleted {
            return Action::Delete {
                removed: live.is_some(),
            };
        }
        let created = if self.created > 0 {
            self.created
        } else {
            self.updated
        };
        Action::Upsert {
            added: live.is_none(),
            created,
        }
    }
}

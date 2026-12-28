use std::cell::Cell;

use crate::tasks::Id;

/// Allocates contiguous task IDs.
///
/// `cursor` is the current allocation position. Repeats temporarily rewind it
/// to reuse the same ID block for each iteration.
///
/// `max` is a high-water mark, one past the highest allocated task ID. Unlike
/// `cursor` it is not rewound by repeats, so nested executors can start above
/// every allocated task even while an enclosing repeat has rewound `cursor`.
pub(crate) struct TaskIds {
    cursor: Cell<u32>,
    max: Cell<u32>,
}

#[derive(Debug, Clone, Copy)]
struct IdCheckpoint {
    cursor: u32,
    max: u32,
}

/// Allocation state for one repeated parser
#[derive(Debug)]
pub(crate) struct RepeatIds {
    start: Id,
    restore: Option<Id>,
}

/// Temporarily moves task ID allocation above every allocated task
pub(crate) struct NestedIds<'a> {
    ids: &'a TaskIds,
    saved: IdCheckpoint,
    start: Id,
}

impl TaskIds {
    pub(crate) fn new() -> Self {
        Self {
            cursor: Cell::new(1),
            max: Cell::new(1),
        }
    }

    /// Current allocation position
    pub(crate) fn cursor(&self) -> Id {
        Id(self.cursor.get())
    }

    /// Allocate the next task ID
    pub(crate) fn allocate(&self) -> Id {
        let id = self.cursor.get();
        let next = id + 1;
        self.cursor.set(next);
        self.max.set(self.max.get().max(next));
        Id(id)
    }

    /// Reclaim an ID from a task that finished immediately and was never stored
    pub(crate) fn reclaim(&self, id: Id) {
        self.cursor.set(id.0);
    }

    /// Reset the allocation cursor to the start of an executor scope
    pub(crate) fn reset_cursor(&self, id: Id) {
        self.cursor.set(id.0);
    }

    /// Start a nested executor scope above every allocated task
    ///
    /// Restores both allocation cursors when the returned guard is dropped.
    pub(crate) fn nested(&self, scope_start: Id) -> NestedIds<'_> {
        let saved = IdCheckpoint {
            cursor: self.cursor.get(),
            max: self.max.get(),
        };
        let start = Id(scope_start.0.max(self.cursor.get()).max(self.max.get()));
        self.cursor.set(start.0);
        NestedIds {
            ids: self,
            saved,
            start,
        }
    }

    /// Start allocation state for a repeated parser
    pub(crate) fn repeat(&self) -> RepeatIds {
        RepeatIds {
            start: self.cursor(),
            restore: None,
        }
    }
}

impl NestedIds<'_> {
    pub(crate) fn start(&self) -> Id {
        self.start
    }
}

impl Drop for NestedIds<'_> {
    fn drop(&mut self) {
        self.ids.cursor.set(self.saved.cursor);
        self.ids.max.set(self.saved.max);
    }
}

impl RepeatIds {
    pub(crate) fn start_iteration(&self, ids: &TaskIds) {
        ids.cursor.set(self.start.0);
    }

    /// Restore the outer cursor after spawning a parser in a repeat iteration
    pub(crate) fn after_spawn(&self, ids: &TaskIds) {
        if let Some(restore) = self.restore {
            let after = ids.cursor();
            debug_assert!(
                after <= restore,
                "scoped_spawn allocated IDs {} past restore target {}",
                after.0,
                restore.0
            );
            ids.cursor.set(restore.0);
        }
    }

    pub(crate) fn finish_iteration(&mut self, ids: &TaskIds) {
        self.restore = Some(ids.cursor());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_scope_starts_above_rewound_cursor_and_restores() {
        let ids = TaskIds::new();
        let mut repeat = ids.repeat();
        repeat.start_iteration(&ids);
        assert_eq!(ids.allocate(), Id(1));
        repeat.finish_iteration(&ids);

        // Simulate an enclosing repeat rewinding below an allocated task.
        repeat.start_iteration(&ids);
        assert_eq!(ids.allocate(), Id(1));

        let nested = ids.nested(Id(1));
        assert_eq!(nested.start(), Id(2));
        assert_eq!(ids.allocate(), Id(2));
        assert_eq!(ids.allocate(), Id(3));
        drop(nested);

        assert_eq!(ids.cursor(), Id(2));
        assert_eq!(ids.allocate(), Id(2));
    }

    #[test]
    fn repeat_restores_cursor_after_spawn() {
        let ids = TaskIds::new();
        let mut repeat = ids.repeat();
        repeat.start_iteration(&ids);
        assert_eq!(ids.allocate(), Id(1));
        repeat.finish_iteration(&ids);

        repeat.start_iteration(&ids);
        assert_eq!(ids.allocate(), Id(1));
        repeat.after_spawn(&ids);
        assert_eq!(ids.cursor(), Id(2));
    }
}

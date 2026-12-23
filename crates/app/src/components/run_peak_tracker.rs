use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

/// Handle tracking peak frame gaps for concurrently executing worker runs without triggering
/// parent re-renders.
#[derive(Clone, Default)]
pub struct RunPeakTracker {
    entries: Rc<RefCell<Vec<(u64, f64)>>>,
    next_id: Rc<Cell<u64>>,
}

impl PartialEq for RunPeakTracker {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.entries, &other.entries)
    }
}

impl RunPeakTracker {
    /// Registers a new run and returns its unique identifier.
    #[must_use]
    pub fn begin(&self) -> u64 {
        let id = self.next_id.get();
        self.next_id.set(id.wrapping_add(1).max(1));
        self.entries.borrow_mut().push((id, 0.0));
        id
    }

    /// Records a newly observed frame gap against every active run.
    pub fn record_gap(&self, gap_ms: f64) {
        for (_id, peak) in self.entries.borrow_mut().iter_mut() {
            if gap_ms > *peak {
                *peak = gap_ms;
            }
        }
    }

    /// Completes the run for `id` and returns the peak frame gap observed while it ran.
    #[must_use]
    pub fn finish(&self, id: u64) -> f64 {
        let mut entries = self.entries.borrow_mut();
        let Some(position) = entries.iter().position(|(entry_id, _)| *entry_id == id) else {
            return 0.0;
        };
        let (_entry_id, peak) = entries.swap_remove(position);
        peak
    }
}

//! Spreads work over the machine's cores, keeping the order of the items.

use std::panic::resume_unwind;
use std::thread;

/// Runs `work` on consecutive runs of at least `least` items and joins what it returns in order.
/// One run stays on the calling thread.
pub fn map_runs<'a, T: Sync, R: Send>(
    items: &'a [T],
    least: usize,
    work: impl Fn(&'a [T]) -> Vec<R> + Sync,
) -> Vec<R> {
    let threads = thread::available_parallelism().map_or(1, usize::from);
    let size = items.len().div_ceil(threads).max(least).max(1);
    if items.len() <= size {
        return work(items);
    }
    let work = &work;
    thread::scope(|scope| {
        let running: Vec<_> = items
            .chunks(size)
            .map(|run| {
                // A machine out of threads still gets its answer, only later.
                thread::Builder::new()
                    .spawn_scoped(scope, move || work(run))
                    .map_err(|_unavailable| run)
            })
            .collect();
        running
            .into_iter()
            .flat_map(|run| match run {
                Ok(thread) => thread.join().unwrap_or_else(|panic| resume_unwind(panic)),
                Err(run) => work(run),
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::map_runs;

    #[test]
    fn the_results_keep_the_order_of_the_items() {
        let items: Vec<usize> = (0..1000).collect();
        for least in [1, 7, 5000] {
            assert_eq!(map_runs(&items, least, <[usize]>::to_vec), items);
        }
        assert_eq!(map_runs(&[] as &[usize], 1, <[usize]>::to_vec), [0; 0]);
    }
}

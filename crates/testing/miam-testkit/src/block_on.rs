//! Synchronous poll-based executor for tests. The library stays runtime-agnostic, so tests drive
//! futures through this minimal executor instead of pulling in a full runtime.

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

/// Waker that unparks the thread that called [`block_on`]. Any poll that completes elsewhere
/// (via another runtime inside the future under test) still routes the wake back here.
struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.unpark();
    }
}

/// Polls a future to completion on the current thread.
///
/// # Arguments
/// * `future` - Future to drive to completion.
///
/// # Returns
/// The future's output once it resolves.
pub fn block_on<F>(future: F) -> F::Output
where
    F: Future,
{
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);

    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(output) => return output,
            Poll::Pending => thread::park(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::future::{Future, ready};
    use std::pin::Pin;
    use std::task::{Context, Poll};

    /// Returns `Pending` on the first poll and schedules itself to be woken, so [`block_on`] has
    /// to park and resume.
    struct YieldOnce {
        polled: bool,
    }

    impl Future for YieldOnce {
        type Output = ();

        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            if self.polled {
                Poll::Ready(())
            } else {
                self.polled = true;
                cx.waker().wake_by_ref();
                Poll::Pending
            }
        }
    }

    #[test]
    fn resolves_an_already_ready_future() {
        assert_eq!(block_on(ready(42)), 42);
    }

    #[test]
    fn resolves_an_async_block() {
        let output = block_on(async {
            let a = ready(2).await;
            let b = ready(3).await;
            a + b
        });

        assert_eq!(output, 5);
    }

    #[test]
    fn resumes_after_a_pending_poll() {
        block_on(YieldOnce { polled: false });
    }
}

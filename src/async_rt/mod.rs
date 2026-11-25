//! Async runtime toolkit.
//!
//! # Asynchronous Computation
//!
//! Rust provide an abstraction over asynchronous computation as the [`Future`] trait. A future is a
//! computation as a state machine, that needs to be polled for it to make progress. Polling a
//! future may returns [`Pending`], denoting that the future is not ready, usually waiting for
//! external event. When such event happens, the future may be able to make further progress, thus
//! needs to be polled again. This process is repeated until the future returns [`Ready`] with the
//! computation result.
//!
//! # Task and Concurrency
//!
//! The advantage of having an asynchronous computation is, with many futures, one can prioritize
//! polling future that is more likely to make progress. Futures can be executed *concurrently*.
//!
//! A future needs be spawned for it to be executed concurrently. Spawned future usually wrapped in
//! a task. A task is a unit managed by the runtime. User usually does not interact directly with
//! task, instead they given an abstraction over what the task is capable of, like a waker or join
//! handle.
//!
//! # I/O Resource and Driver
//!
//! The most common event source that a future interested in, is I/O event. A future may be waiting
//! for read event on a listener socket. Or a future may be waiting a stream socket to be writable.
//!
//! Event sources are monitored outside the future. When one or more events are emitted, associated
//! task needs to be woken up for execution. In rust, waking up a task is abstracted by the
//! [`Waker`] struct.
//!
//! # Scheduler and Executor
//!
//! When an event is emitted, associated task is usually not polled immediately, instead its
//! scheduled to be executed later. This allows for multiple executor to runs in multiple threads,
//! pulling tasks from scheduler to distribute execution.
//!
//! # Async Runtime
//!
//! A basic async runtime should have at least following capabilities:
//!
//! * monitor events and wakes appropriate tasks
//! * manage task lifetime, scheduling, and execution
//!
//! Both capabilities can be designed independently, connected by the [`Waker`] struct.
//!
//! The runtime I/O driver monitors for event. When an events is emitted, it wakes the appropriate
//! wakers. The waker implementation may schedule the task for execution. Then the runtime executor
//! pull task from the schedule to be polled. When there is no more task to execute, the runtime
//! back to monitoring for event.
//!
//! # Multithreading
//!
//! To take advantage of multicore system, multiple executor may run in multiple threads. This way,
//! not only futures run concurrently, but also in parallel.
//!
//! To maximize parallelism, tasks distribution must also be balanced. One thread may not sleep
//! while other busy executing. The runtime can provide support for this.
//!
//! One strategy that may be used is task stealing. When one thread run out of task to execute, it
//! steals tasks from a global or other thread scheduler.
//!
//! # Offloading CPU Bound Operation
//!
//! Futures is expected to be non-blocking. It should not perform expensive CPU bound operation,
//! like hash computing. Otherwise it will disrupt concurrency, starving other futures for
//! execution.
//!
//! When an expensive CPU bound operation is required, it should be executed in separate thread,
//! then use non-blocking synchronization, like async channel, to retrieve the result.
//!
//! Runtime can provide support for this. For example, by maintaining a thread pool for blocking
//! operation, and provide interface to run a blocking operation as a future.
//!
//! # Timer
//!
//! Runtime may also maintains a timer. Instead of creating OS timer for every timer usage, the
//! runtime can wait for the nearest timers deadline, emit an event and repeat.
//!
//! [`Pending`]: core::task::Poll::Pending
//! [`Ready`]: core::task::Poll::Ready
//! [`Waker`]: core::task::Waker

use core::pin::Pin;
use core::task::Poll;

use genos::fd::AsFd;
use seryu::event::Interest;
use seryu::os::Socket;

use crate::app::TaskId;

// component are abstracted because one component may have many generics and trait bounds, so its
// easier to just bounds to one trait

pub trait Task: AsFd {
    fn execute(self: Pin<&mut Self>, interest: Interest) -> Poll<()>;
}

pub trait Storage {
    type Task: Task;

    fn peek_id(&self) -> TaskId;

    fn add(&mut self, socket: Socket);

    fn get_mut(&mut self, id: TaskId) -> Option<Pin<&mut Self::Task>>;

    fn remove(&mut self, id: TaskId);
}

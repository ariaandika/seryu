use seryu::event::Interest;
use seryu::os::Socket;

use crate::app::{EventKind, GlobalRt, TaskId};
use crate::client::{Storage, Task};
use crate::shared::Spawner;

// ===== ClientExecutor =====

pub struct ClientExecutor<S> {
    clients: S,
}

impl<S: Storage> ClientExecutor<S> {
    pub fn new(clients: S) -> Self {
        Self { clients }
    }

    pub fn create(&mut self, socket: Socket) {
        if let Err(err) = GlobalRt
            .poll
            .add(&socket, EventKind::Client(self.clients.peek_id()))
        {
            eprintln!("failed to create client: {err}");
            return;
        }
        self.clients.add(socket);
    }

    pub fn execute(&mut self, id: TaskId, interest: Interest) {
        let Some(pin_task) = self.clients.get_mut(id) else {
            return;
        };
        if pin_task.execute(interest).is_ready() {
            self.remove(id);
        }
    }

    pub fn remove(&mut self, id: TaskId) {
        let Some(task) = self.clients.get_mut(id) else { return };
        let _ = GlobalRt.poll.delete(&*task.into_ref());
        self.clients.remove(id);
    }
}

impl<S: Storage> Spawner for &mut ClientExecutor<S> {
    fn spawn(&mut self, socket: Socket) {
        self.create(socket);
    }
}

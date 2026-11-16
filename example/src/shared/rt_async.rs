use seryu::os::Socket;

pub trait Spawner {
    fn spawn(&mut self, socket: Socket);
}

impl<T: Spawner> Spawner for &mut T {
    fn spawn(&mut self, socket: Socket) {
        T::spawn(self, socket);
    }
}

use seryu::os::Socket;

pub trait Spawner {
    fn spawn(&mut self, socket: Socket);
}

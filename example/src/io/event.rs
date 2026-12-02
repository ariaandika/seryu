use seryu::event::Event as event;

use crate::task::TaskId;

#[derive(Clone)]
#[repr(transparent)]
pub struct Event(event);

impl Event {
    pub(super) const fn from_raw(event: event) -> Self {
        Self(event)
    }

    pub fn id(&self) -> TaskId {
        // `IoRegistry` uses `TaskId` as `EventData`
        TaskId::from_raw(self.0.data())
    }
}

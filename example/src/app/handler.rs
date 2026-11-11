use crate::http::{Handler, Request};

// ===== AsyncHandler =====

pub struct AsyncHandler<F>(F);

impl<F> AsyncHandler<F> {
    pub fn new(f: F) -> Self {
        Self(f)
    }
}

impl<F: Fn(Request) -> Fut, Fut: Future<Output = ()> + 'static> Handler for AsyncHandler<F> {
    type Future = Fut;

    fn handle(&self, req: Request) -> Self::Future {
        (self.0)(req)
    }
}

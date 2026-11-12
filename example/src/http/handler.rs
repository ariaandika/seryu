use crate::http::Request;

// ===== Handler =====

pub trait Handler {
    type Future: Future<Output = ()>;

    fn handle(&self, req: Request) -> Self::Future;
}

// ===== AsyncHandler =====

pub fn handler_fn<F, Fut>(f: F) -> AsyncHandler<F>
where
    F: Fn(Request) -> Fut,
    Fut: Future,
{
    AsyncHandler(f)
}

#[derive(Debug, Clone, Copy)]
pub struct AsyncHandler<F>(F);

impl<F, Fut> Handler for AsyncHandler<F>
where
    F: Fn(Request) -> Fut,
    Fut: Future<Output = ()>,
{
    type Future = Fut;

    fn handle(&self, req: Request) -> Self::Future {
        (self.0)(req)
    }
}

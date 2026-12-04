use core::task::Poll;
use core::{error, fmt};

use seryu::postgres::{DecodeError, backend};

// ===== Query =====

#[derive(Debug)]
pub struct Startup {
    phase: Phase,
}

#[derive(Debug, Clone, Copy)]
enum Phase {
    Auth,
    Params,
    Complete,
}

impl Startup {
    pub fn new() -> Self {
        Self { phase: Phase::Auth }
    }

    pub fn poll_msg(&mut self, msg: backend::Message<'_>) -> Poll<Result<(), StartupError>> {
        use StartupError as E;
        use backend::{AuthenticationKind as A, BackendType as B};
        match &self.phase {
            Phase::Auth => {
                let auth = msg.decode_checked::<backend::Authentication>()?;
                match auth.kind() {
                    Some(A::Ok) => {}
                    // Some(A::CleartextPassword) => todo!(),
                    // Some(A::GSS) => todo!(),
                    // Some(A::SSPI) => todo!(),
                    // Some(A::SASL) => todo!(),
                    ty => return Poll::Ready(Err(E::UnsupportedAuth(ty))),
                }
                self.phase = Phase::Params;
                Poll::Pending
            }
            Phase::Params => {
                match msg.ty() {
                    B::BackendKeyData => Poll::Pending,  // TODO: pg: backend key data
                    B::ParameterStatus => Poll::Pending, // TODO: pg: parameter status
                    B::ReadyForQuery => {
                        self.phase = Phase::Complete;
                        Poll::Ready(Ok(()))
                    }
                    ty => Poll::Ready(Err(E::UnexpectedMsg(ty))),
                }
            }
            Phase::Complete => Poll::Ready(Ok(())),
        }
    }
}

// ===== Error =====

#[derive(Debug)]
pub enum StartupError {
    UnsupportedAuth(Option<backend::AuthenticationKind>),
    UnexpectedMsg(backend::BackendType),
    Decode(DecodeError),
}

impl error::Error for StartupError {}

impl fmt::Display for StartupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedAuth(auth) => {
                write!(f, "unsupported startup authentication")?;
                if let Some(auth) = auth {
                    write!(f, ": {auth:?}")?;
                }
                Ok(())
            }
            Self::UnexpectedMsg(ty) => write!(f, "unexpected message in startup: {ty:?}"),
            Self::Decode(err) => err.fmt(f),
        }
    }
}

impl From<DecodeError> for StartupError {
    fn from(err: DecodeError) -> Self {
        Self::Decode(err)
    }
}

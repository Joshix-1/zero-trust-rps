use super::state::{RpsState, UserMoveMethods};

#[repr(u8)]
#[derive(Clone, Copy)]
pub enum UserMoveKind {
    JoinRoom,
    Play,
    ConfirmPlay,
    BackToRoom,
}

impl UserMoveMethods for UserMoveKind {
    fn allowed_state(&self) -> RpsState {
        use UserMoveKind::*;
        match self {
            JoinRoom => RpsState::BeforeRoom,
            Play => RpsState::InRoom,
            ConfirmPlay => RpsState::Played,
            BackToRoom => RpsState::Confirmed,
        }
    }

    fn resulting_state(&self) -> RpsState {
        use UserMoveKind::*;
        match self {
            JoinRoom => RpsState::InRoom,
            Play => RpsState::Played,
            ConfirmPlay => RpsState::Confirmed,
            BackToRoom => RpsState::InRoom,
        }
    }
}

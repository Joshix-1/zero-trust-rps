use uuid::Uuid;

use crate::common::message::Round;

use super::{simple_move::SimpleUserMove, state::RpsState};

pub struct UserState {
    pub user_id: Uuid,
    pub state: RpsState,
}

impl From<&crate::common::message::User> for UserState {
    fn from(value: &crate::common::message::User) -> Self {
        UserState {
            user_id: value.id,
            state: value.state.into(),
        }
    }
}

pub fn move_is_allowed(
    user_id: Uuid,
    move_data: SimpleUserMove,
    users: impl IntoIterator<Item = impl Into<UserState>>,
    round: Option<&Round>,
) -> bool {
    if matches!(move_data, SimpleUserMove::JoinRoom(_)) {
        // JoinRoom is only not allowed if a user with that id already is in room
        !users
            .into_iter()
            .map(Into::<UserState>::into)
            .any(|u| u.user_id == user_id)
    } else if !round.is_some_and(|round| round.users.contains(&user_id)) {
        false // User cannot move
    } else {
        let allowed_state = move_data.allowed_state();
        let mut users = users.into_iter().map(Into::<UserState>::into);
        let others_allowed_states: [_; 2] = [allowed_state, move_data.resulting_state()];
        if let Some(round) = round {
            for user in users {
                if user.user_id == user_id {
                    if user.state != allowed_state {
                        return false;
                    }
                } else if round.users.contains(&user.user_id) {
                    // only care about users in round
                    if !others_allowed_states.contains(&user.state) {
                        return false;
                    }
                }
            }

            true
        } else {
            // can only start round if all are InRoom
            allowed_state == RpsState::InRoom && users.all(|state| state.state == RpsState::InRoom)
        }
    }
}

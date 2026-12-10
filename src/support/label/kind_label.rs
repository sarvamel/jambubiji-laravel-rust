use crate::models::MovementKind;

pub(crate) fn kind_label(kind: MovementKind) -> &'static str {
    match kind {
        MovementKind::Receive => "receive",
        MovementKind::Issue => "issue",
        MovementKind::Adjust => "adjust",
        MovementKind::TransferIn => "transfer_in",
        MovementKind::TransferOut => "transfer_out",
        MovementKind::Commit => "commit",
    }
}

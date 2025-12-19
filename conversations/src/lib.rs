mod api;
mod conversation;
mod errors;
mod inbox;

pub use api::*;

#[cfg(test)]
use conversation::{ConversationStore, GroupTestConvo, PrivateV1Convo};
use inbox::Inbox;

mod tests {

    use super::*;

    #[test]
    fn dev() {
        let mut store: ConversationStore = ConversationStore::new();

        let raya = Inbox::new("Raya");
        let saro = PrivateV1Convo::new();
        let pax = GroupTestConvo::new();

        store.insert(raya);
        let saro_id = store.insert(saro);
        store.insert(pax);

        for id in store.conversation_ids().collect::<Vec<_>>() {
            let a = store.get_mut(&id).unwrap();
            a.send_frame(b"test message").unwrap();
            println!("Conversation ID: {} :: {:?}", id, a);
        }

        for id in store.conversation_ids().collect::<Vec<_>>() {
            let a = store.get_mut(&id).unwrap();
            let _ = a.handle_frame(&[0x1, 0x2]);
        }

        println!("ID -> {}", store.get(&saro_id).unwrap().id());
    }
}

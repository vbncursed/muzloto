pub mod v1 {
    tonic::include_proto!("muzloto.game.v1");
}

mod cards;
pub use cards::card;

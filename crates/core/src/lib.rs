//! PrimaPorts — cœur de l'application : collecte native (Windows), rapprochement des prises, conseils,
//! réglages et journal. Tout ce qui ne dépend pas de Windows est testé sur n'importe quel système.
pub mod edid;
pub mod engine;
pub mod model;
pub mod ports;
pub mod text;

#[cfg(windows)]
pub mod collect;
#[cfg(windows)]
pub mod watch;
#[cfg(windows)]
pub mod win;

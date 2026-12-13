mod glue;
mod scan;

use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

pub const ITEM: &str = "mineral_detector:detector_minerales";

#[derive(Default)]
pub struct Detector {
    /// Claves de bloque, en el mismo orden que scan::ORES.
    ores: OnceLock<Vec<BlockKey>>,
    /// Ultimo uso por jugador (cooldown de 3 s).
    last_use: Mutex<HashMap<String, Instant>>,
}

#[mod_api::sunrise_mod]
impl Hooks for Detector {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let keys: Vec<BlockKey> = scan::ORES
            .iter()
            .map(|ore| registrar.block_key(ore.id))
            .collect();
        let _ = self.ores.set(keys);
    }

    // ADAPT 1: nombre, firma y tipo de retorno del hook de clic derecho con item.
    fn right_click_item(
        &self,
        host: HostSide<'_>,
        event: &mut RightClickItemEvent<'_>,
    ) -> Option<InteractionResult> {
        // El escaneo es del servidor; el cliente no predice nada.
        if let HostSide::Server(host) = host {
            if glue::event_holds_detector(host, event) {
                glue::use_detector(self, host);
            }
        }
        None
    }
}

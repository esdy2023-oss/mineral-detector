use crate::{scan, Detector, ITEM};
use mod_api::*;
use std::time::Instant;

// ADAPT 2: comprobar que el item del evento es el Detector de Minerales.
pub fn event_holds_detector(host: &mut dyn ServerHost, event: &RightClickItemEvent<'_>) -> bool {
    let Ok(id) = Identifier::parse(ITEM) else {
        return false;
    };
    let Some(detector) = host.item_key(&id) else {
        return false;
    };
    event.stack.is_some_and(|stack| stack.item() == detector)
}

// ADAPT 3: posicion de bloque del jugador (x, y, z).
fn player_block_pos(host: &mut dyn ServerHost, player: &PlayerRef) -> [i32; 3] {
    player.entity().block_pos(host)
}

// ADAPT 4: sonido desde el servidor, audible para el jugador.
fn play_sound(host: &mut dyn ServerHost, player: &PlayerRef, sound: &str, pitch: f32) {
    let pos = player_block_pos(host, player);
    if let Some(level) = player.entity().level(host) {
        let _ = level.play_sound(host, pos, sound, 1.0, pitch);
    }
}

pub fn use_detector(detector: &Detector, host: &mut dyn ServerHost) {
    let Some(player) = host.players().acting_player() else {
        return;
    };

    // Cooldown de 3 s por jugador.
    let key = format!("{:?}", player.uuid());
    {
        let Ok(mut last) = detector.last_use.lock() else {
            return;
        };
        let elapsed = last.get(&key).map(|t| t.elapsed());
        if !scan::ready(elapsed) {
            return;
        }
        last.insert(key, Instant::now());
    }

    let Some(level) = player.entity().level(host) else {
        return;
    };
    let Some(ores) = detector.ores.get() else {
        return;
    };
    let origin = player_block_pos(host, &player);

    let hit = scan::scan(origin, scan::RADIUS, |pos| {
        let block = level.block(host, pos)?;
        ores.iter().position(|key| *key == block)
    });

    match hit {
        Some(hit) => {
            let name = scan::ORES[hit.ore].name;
            let _ = player.action_bar(
                host,
                Text::literal(scan::found_message(name, hit.distance)),
            );
            play_sound(host, &player, "minecraft:entity.experience_orb.pickup", 1.0);
        }
        None => {
            let _ = player.action_bar(host, Text::literal(scan::NONE_MESSAGE));
            play_sound(host, &player, "minecraft:block.note_block.bass", 0.5);
        }
    }
      }

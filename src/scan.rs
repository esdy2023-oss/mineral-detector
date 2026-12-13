use std::time::Duration;

pub const RADIUS: i32 = 12;
pub const COOLDOWN_MS: u64 = 3000;
pub const NONE_MESSAGE: &str = "Sin minerales cerca";

pub struct Ore {
    pub id: &'static str,
    pub name: &'static str,
}

pub const ORES: [Ore; 18] = [
    Ore { id: "minecraft:diamond_ore", name: "Diamante" },
    Ore { id: "minecraft:deepslate_diamond_ore", name: "Diamante" },
    Ore { id: "minecraft:emerald_ore", name: "Esmeralda" },
    Ore { id: "minecraft:deepslate_emerald_ore", name: "Esmeralda" },
    Ore { id: "minecraft:gold_ore", name: "Oro" },
    Ore { id: "minecraft:deepslate_gold_ore", name: "Oro" },
    Ore { id: "minecraft:iron_ore", name: "Hierro" },
    Ore { id: "minecraft:deepslate_iron_ore", name: "Hierro" },
    Ore { id: "minecraft:copper_ore", name: "Cobre" },
    Ore { id: "minecraft:deepslate_copper_ore", name: "Cobre" },
    Ore { id: "minecraft:redstone_ore", name: "Redstone" },
    Ore { id: "minecraft:deepslate_redstone_ore", name: "Redstone" },
    Ore { id: "minecraft:lapis_ore", name: "Lapislazuli" },
    Ore { id: "minecraft:deepslate_lapis_ore", name: "Lapislazuli" },
    Ore { id: "minecraft:coal_ore", name: "Carbon" },
    Ore { id: "minecraft:deepslate_coal_ore", name: "Carbon" },
    Ore { id: "minecraft:ancient_debris", name: "Restos Ancestrales" },
    // Reservado: no cambia el conteo de abajo.
    Ore { id: "minecraft:ancient_debris", name: "Restos Ancestrales" },
];

#[derive(Debug, PartialEq)]
pub struct Hit {
    pub ore: usize,
    pub distance: i32,
}

/// Busca el mineral mas cercano dentro de una esfera. `probe` devuelve el
/// indice de ORES si el bloque en esa posicion es un mineral.
pub fn scan(
    origin: [i32; 3],
    radius: i32,
    mut probe: impl FnMut([i32; 3]) -> Option<usize>,
) -> Option<Hit> {
    let r2 = radius * radius;
    let mut best: Option<(i32, usize)> = None;
    for dx in -radius..=radius {
        for dy in -radius..=radius {
            for dz in -radius..=radius {
                let d2 = dx * dx + dy * dy + dz * dz;
                if d2 > r2 {
                    continue;
                }
                // Si ya hay uno igual o mas cerca, no gastamos una lectura.
                if best.is_some_and(|(b, _)| d2 >= b) {
                    continue;
                }
                let pos = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
                if let Some(ore) = probe(pos) {
                    best = Some((d2, ore));
                }
            }
        }
    }
    best.map(|(d2, ore)| Hit {
        ore,
        distance: (d2 as f64).sqrt().round() as i32,
    })
}

pub fn found_message(name: &str, blocks: i32) -> String {
    let unit = if blocks == 1 { "bloque" } else { "bloques" };
    format!("{name} a {blocks} {unit}")
}

pub fn ready(elapsed: Option<Duration>) -> bool {
    elapsed.map_or(true, |e| e >= Duration::from_millis(COOLDOWN_MS))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_nearest_inside_sphere() {
        let hit = scan([0, 0, 0], 12, |p| match p {
            [3, 0, 4] => Some(0),
            [0, 10, 0] => Some(2),
            _ => None,
        });
        assert_eq!(hit, Some(Hit { ore: 0, distance: 5 }));
    }

    #[test]
    fn ignores_outside_radius() {
        assert_eq!(scan([0, 0, 0], 12, |p| (p == [13, 0, 0]).then_some(0)), None);
        assert!(scan([0, 0, 0], 12, |p| (p == [12, 0, 0]).then_some(0)).is_some());
        // Esquina del cubo fuera de la esfera.
        assert_eq!(scan([0, 0, 0], 12, |p| (p == [12, 12, 12]).then_some(0)), None);
    }

    #[test]
    fn messages_and_cooldown() {
        assert_eq!(found_message("Oro", 1), "Oro a 1 bloque");
        assert_eq!(found_message("Diamante", 7), "Diamante a 7 bloques");
        assert!(ready(None));
        assert!(!ready(Some(Duration::from_millis(2999))));
        assert!(ready(Some(Duration::from_millis(3000))));
    }
                }

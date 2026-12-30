mod drunkard;
mod empty;
mod life;
mod map;
mod rect;
mod rooms;

mod prelude {
    pub use super::map::Map;
    pub use super::map::Tile;
    pub use super::rect::Rect;
    pub use super::MapGenerator;
    pub use glam::IVec2;
    pub use line_drawing::WalkGrid;
    pub use rand::prelude::*;
}

pub use drunkard::DrunkardGenerator;
pub use empty::EmptyGenerator;
pub use life::ConwayLifeGenerator;
pub use map::Map;
pub use map::Tile;
pub use rooms::RoomsGenerator;

use prelude::*;

pub trait MapGenerator {
    fn generate(&self, rng: &mut StdRng, size: IVec2) -> Map;
}

// TODO: implement possibility to do map generation composition (mix multiple generators)
// TODO: implement space straversal and room detector
// TODO: dijkstra plotting to determine distinct not connected rooms
// TODO: dijkstra plotting to place enemies, players at positions relative to wall sides
// TODO: dijkstra plotting to identify 1 tile wide tunnels

pub struct RandomMapGenerator {}

impl MapGenerator for RandomMapGenerator {
    fn generate(&self, rng: &mut StdRng, size: IVec2) -> Map {
        let generator: Box<dyn MapGenerator> = match rng.random_range(0..4) {
            0 => Box::<ConwayLifeGenerator>::default(),
            1 => Box::<DrunkardGenerator>::default(),
            2 => Box::<RoomsGenerator>::default(),
            _ => Box::new(EmptyGenerator {}),
        };
        generator.generate(rng, size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_generators_produce_valid_maps() {
        let size = IVec2::new(40, 30);
        let mut rng = StdRng::seed_from_u64(42);

        for generator in [
            Box::<ConwayLifeGenerator>::default() as Box<dyn MapGenerator>,
            Box::<DrunkardGenerator>::default(),
            Box::<RoomsGenerator>::default(),
            Box::new(EmptyGenerator {}),
        ] {
            let map = generator.generate(&mut rng, size);
            assert_eq!(map.size(), size);
            assert!(
                map.iter().any(|t| *t == Tile::Floor),
                "generated map should contain at least one floor tile"
            );
            for edge in map.get_edge() {
                assert_eq!(map[edge], Tile::Wall, "edge tile {edge} should be wall");
            }
        }
    }

    #[test]
    fn random_generator_can_select_conway_life() {
        // Seed chosen so first roll hits branch 0 (ConwayLifeGenerator)
        let size = IVec2::new(30, 20);
        let mut hit_conway = false;
        for seed in 0..50 {
            let mut probe = StdRng::seed_from_u64(seed);
            if probe.random_range(0..4) == 0 {
                let mut rng_a = StdRng::seed_from_u64(seed);
                let _ = rng_a.random_range(0..4);
                let expected = ConwayLifeGenerator::default().generate(&mut rng_a, size);

                let mut rng_b = StdRng::seed_from_u64(seed);
                let actual = RandomMapGenerator {}.generate(&mut rng_b, size);
                assert_eq!(
                    actual.iter().copied().collect::<Vec<_>>(),
                    expected.iter().copied().collect::<Vec<_>>()
                );
                hit_conway = true;
                break;
            }
        }
        assert!(hit_conway, "expected to exercise ConwayLifeGenerator branch");
    }

    #[test]
    fn drunkard_generator_terminates_even_with_high_floor_ratio() {
        let size = IVec2::new(20, 15);
        let mut rng = StdRng::seed_from_u64(7);
        let generator = DrunkardGenerator {
            walk_ratio: 0.05,
            floor_ratio: 1.0,
        };
        let map = generator.generate(&mut rng, size);
        let floor_count = map.iter().filter(|t| **t == Tile::Floor).count();
        let max_interior = ((size.x - 2) * (size.y - 2)) as usize;
        assert_eq!(floor_count, max_interior);
    }

    #[test]
    fn neighbor_delta_consts_match_methods() {
        assert_eq!(Map::NEIGHBOR_DELTAS, Map::get_neighbor_deltas());
        assert_eq!(Map::WASD_NEIGHBOR_DELTAS, Map::get_wasd_neighbor_deltas());
    }
}

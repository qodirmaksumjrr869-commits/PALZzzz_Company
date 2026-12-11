use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Planet { Mars, Venus, Mercury, Titan, Neptune, Uranus }

impl Planet {
    pub fn all() -> [Planet; 6] {
        [Planet::Mars, Planet::Venus, Planet::Mercury, Planet::Titan, Planet::Neptune, Planet::Uranus]
    }
    pub fn name(self) -> &'static str {
        match self {
            Planet::Mars => "MARS", Planet::Venus => "VENUS", Planet::Mercury => "MERCURY",
            Planet::Titan => "TITAN", Planet::Neptune => "NEPTUNE", Planet::Uranus => "URANUS"
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Planet::Mars => "Red desert / beginner zone",
            Planet::Venus => "Volcanic heat / thermal suit recommended",
            Planet::Mercury => "Bright craters / extreme temperature",
            Planet::Titan => "Frozen methane fields / low visibility",
            Planet::Neptune => "Deep blue storms / advanced equipment",
            Planet::Uranus => "Icy caverns / rare resources"
        }
    }
    pub fn unlocked_by_default(self) -> bool { self == Planet::Mars }
    pub fn color(self) -> [f32; 4] {
        match self {
            Planet::Mars => [0.55,0.22,0.18,1.0], Planet::Venus => [0.78,0.42,0.16,1.0],
            Planet::Mercury => [0.48,0.48,0.50,1.0], Planet::Titan => [0.34,0.48,0.55,1.0],
            Planet::Neptune => [0.12,0.25,0.68,1.0], Planet::Uranus => [0.25,0.63,0.68,1.0]
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub name: String,
    pub amount: u32,
    pub value: u32,
    pub kind: ItemKind,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ItemKind { Sample, Mineral, Food, Gear }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Contract {
    pub title: String,
    pub required: Vec<(String, u32)>,
    pub reward: u32,
    pub seconds_left: f32,
    pub penalty_applied: bool,
    pub active: bool,
}
impl Contract {
    pub fn starter() -> Self {
        Self {
            title: "THE HUNGRY OVERLORD".into(),
            required: vec![("Alien Protein Pack".into(), 2), ("Galactic Nutrient Bar".into(), 1)],
            reward: 2500, seconds_left: 180.0, penalty_applied: false, active: true
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayerData {
    pub credits: i64,
    pub inventory: Vec<Item>,
    pub unlocked: Vec<Planet>,
    pub current_planet: Planet,
    pub health: f32,
    pub oxygen: f32,
    pub samples_collected: u32,
    pub contract: Contract,
}
impl Default for PlayerData {
    fn default() -> Self {
        Self {
            credits: 1200,
            inventory: vec![
                Item { name: "Alien Protein Pack".into(), amount: 0, value: 350, kind: ItemKind::Food },
                Item { name: "Galactic Nutrient Bar".into(), amount: 0, value: 500, kind: ItemKind::Food },
                Item { name: "Rare Creature Extract".into(), amount: 0, value: 900, kind: ItemKind::Food },
                Item { name: "Raw Alien Sample".into(), amount: 0, value: 100, kind: ItemKind::Sample },
                Item { name: "Titanium Ore".into(), amount: 0, value: 180, kind: ItemKind::Mineral },
            ],
            unlocked: vec![Planet::Mars],
            current_planet: Planet::Mars,
            health: 100.0, oxygen: 100.0, samples_collected: 0,
            contract: Contract::starter(),
        }
    }
}
impl PlayerData {
    pub fn count(&self, name: &str) -> u32 {
        self.inventory.iter().find(|i| i.name == name).map(|i| i.amount).unwrap_or(0)
    }
    pub fn add(&mut self, name: &str, amount: u32, value: u32, kind: ItemKind) {
        if let Some(item) = self.inventory.iter_mut().find(|i| i.name == name) {
            item.amount = item.amount.saturating_add(amount);
        } else {
            self.inventory.push(Item { name: name.into(), amount, value, kind });
        }
    }
    pub fn remove(&mut self, name: &str, amount: u32) -> bool {
        if let Some(item) = self.inventory.iter_mut().find(|i| i.name == name) {
            if item.amount >= amount { item.amount -= amount; return true; }
        }
        false
    }
}

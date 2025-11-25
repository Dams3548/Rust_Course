use std::io::{self, Write};

fn get_player_input() -> String {
    print!("> ");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_lowercase()
}

struct Player {
    name: String,
    health: u16,
    items: Vec<Item>,
    weapon: Option<Weapon>
}

impl Player {

    fn new(name : String) -> Player {
        Player {
            name,
            health: 50,
            items: Vec::new(),
            weapon: None
        }
    }

    fn attack(&self) -> u32 {
        if let Some(ref weapon) = self.weapon {
            return weapon.attack();
        }
        return 1;
    }

    fn useItem(&mut self, index: usize) {
        if index >= self.items.len() {
            println!("You don't have any items to use");
            return;
        }
        
        let item : Item = self.items.remove(index);
        match item {
            Item::Cheese => {
                println!("Hmm a delicious piece of manchego, +5 health");
                self.health += 5;
            },

            Item::Mini => {
                println!("+10 health");
                self.health += 10;
            },

            Item::Medkit => {
                println!("+20 health");
                self.health += 20;
            }
        }
        return;
    }
}

struct Monster {
    name: String,
    health: u16,
    damage: u16
}

impl Monster {
    fn new(name: String) -> Monster {
        Monster {
            name,
            health: 30,
            damage: 10
        }

    }

    fn attack(&mut self) -> u16 {
        self.damage
    }

    fn take_damage(&mut self, damage: u16) {
        self.health -= damage;
        if self.health <= 0 {
            println!("The monster has been slain")
        }
    }

}
enum Weapon {
    Sword
}

impl Weapon {
    fn attack(&self) -> u32 {
        match self {
            Weapon::Sword => return(5)
        }
    }
}

enum Item {
    Cheese,
    Mini,
    Medkit
}

enum RoomType {
    Dungeon,
    Plains,
    Library,
    Bedrooom
}
struct Room {
    room_type: RoomType,
    description: String,
    items: [Item]
}

fn main() {
    let mut player = Player::new();
    let rooms = 
}

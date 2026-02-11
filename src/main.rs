#[derive(Debug, Clone)]
struct Flight {
    origin: String,
    destination: String,
    price: f32,
    passangers: u16,
}

impl Flight {
    fn new(origin: String, destination: String, price: f32, passangers: u16) -> Self {
        Self {
            origin,
            destination,
            price,
            passangers
        }
    }
}

impl Flight {
    fn change_destination(self: &mut Self, new_destination: String) -> &mut Self {
        self.destination = new_destination;
        println!("\x1b[32mDestination updated!\x1b[0m");
        self
    }

    fn increase_price(self: &mut Self) -> &mut Self {
        self.price *= 1.2;
        println!("\x1b[32mPrice updated!\x1b[0m");
        self
    }

    fn itinerary(&self) {
        println!("\tOrigin: {}\n\tdestination: {}",
        self.origin,
        self.destination);
    }
}

fn main() {
    let mut flight: Flight = Flight::new(
        String::from("Brazil"),
        String::from("New Zeland"),
        7859.90,
        300
    );

    flight
        .change_destination(String::from("Chile"))
        .increase_price()
        .itinerary();

    println!("{flight:#?}");

    let new_flight: Flight = Flight {
        price: 789.99,
        passangers: 260,
        ..flight.clone()
    };

    std::mem::drop(flight);

    println!("{new_flight:#?}");
}

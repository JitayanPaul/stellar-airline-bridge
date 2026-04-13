#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol, Vec};

#[contracttype]
#[derive(Clone)]
pub struct Flight {
    pub id: Symbol,
    pub price: i128,
    pub capacity: u32,
    pub booked_count: u32,
}

const FLIGHTS: Symbol = symbol_short!("FLIGHTS");

#[contract]
pub struct AirlineBridge;

#[contractimpl]
impl AirlineBridge {
    // Initialize a new flight on the bridge
    pub fn add_flight(env: Env, id: Symbol, price: i128, capacity: u32) {
        let mut flights: Vec<Flight> = env.storage().instance().get(&FLIGHTS).unwrap_or(Vec::new(&env));
        
        let new_flight = Flight {
            id,
            price,
            capacity,
            booked_count: 0,
        };
        
        flights.push_back(new_flight);
        env.storage().instance().set(&FLIGHTS, &flights);
    }

    // Book a flight using the bridge
    pub fn book_flight(env: Env, user: Address, flight_id: Symbol) -> bool {
        user.require_auth();
        
        let mut flights: Vec<Flight> = env.storage().instance().get(&FLIGHTS).unwrap_or(Vec::new(&env));
        let mut found = false;

        for i in 0..flights.len() {
            let mut flight = flights.get(i).unwrap();
            if flight.id == flight_id && flight.booked_count < flight.capacity {
                flight.booked_count += 1;
                flights.set(i, flight);
                found = true;
                break;
            }
        }

        if found {
            env.storage().instance().set(&FLIGHTS, &flights);
        }
        
        found
    }

    // Get flight details
    pub fn get_flights(env: Env) -> Vec<Flight> {
        env.storage().instance().get(&FLIGHTS).unwrap_or(Vec::new(&env))
    }
}
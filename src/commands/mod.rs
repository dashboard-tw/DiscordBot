mod admin;
pub mod datasets;
mod environment;
mod living;
mod ping;
mod info;
mod society;
mod transport;
mod weather;
mod disaster;
mod energy;
mod medical;
mod agriculture;
mod land;
mod population;
mod business;
mod tourism;
mod labor;
mod facility;
mod election;
mod weather_sites;
mod docs;

pub mod presentation;

use crate::bot::{Data, Error};

pub fn all() -> Vec<poise::Command<Data, Error>> {
    vec![
        ping::ping(),
        info::info(),
        admin::refresh(),
        weather::command(),
        environment::command(),
        living::command(),
        transport::command(),
        society::command(),
        disaster::command(),
        energy::command(),
        medical::command(),
        agriculture::command(),
        land::command(),
        population::command(),
        business::command(),
        tourism::command(),
        labor::command(),
        facility::command(),
        election::command(),
        docs::command(),
    ]
}

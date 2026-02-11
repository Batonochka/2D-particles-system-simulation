use crate::particle::Particle;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct SimData
{
    pub lx: f64,
    pub ly: f64,
    pub time: f64,
    pub particles: Vec<Particle>,
}
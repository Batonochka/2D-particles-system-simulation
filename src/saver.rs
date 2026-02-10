use crate::particlesystem::{self, Grid2DConfig, ParticleSystem};
use crate::particle::Particle;
use crate::vect2d::{Point2D, Vect2D};
use std::fs;
use std::{fs::File, io::{Write, Read}};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct SimData
{
    pub lx: f64,
    pub ly: f64,
    pub time: f64,
    pub particles: Vec<Particle>,
}
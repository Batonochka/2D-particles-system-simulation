use std::fmt;
use serde::{Serialize, Deserialize};
use crate::vect2d::{Point2D, Vect2D};

#[derive(Serialize, Deserialize, Clone, Copy)]
pub struct Particle
{
    pub mass: f64,
    pub pos: Point2D,
    pub vel: Vect2D,
    pub charge: f64,
}

impl Particle
{
    pub fn new(mass: f64, pos: Point2D) -> Self
    {
        Self{mass, pos, vel: Vect2D::default(), charge: f64::default()}
    }
    pub fn new_vel(mass: f64, pos: Point2D, vel: Vect2D) -> Self
    {
        Self{mass, pos, vel, charge: f64::default()}
    }
}
impl fmt::Display for Particle
{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result
    {
        write!(f, "Particle m={:.2},q={:.2}, pos={}, vel={}",
               self.mass, self.charge, &self.pos, &self.vel)?;
        Ok(())
    }   
}
// impl Clone for Particle {
//     fn clone(&self) -> Self {
//         Self { mass: self.mass, pos: self.pos.clone(), vel: self.vel.clone(), charge: self.charge}
//     }
// }
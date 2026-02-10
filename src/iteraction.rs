use crate::vect2d::Vect2D;
use crate::particle::Particle;


pub trait Interaction: Send + Sync
{
    fn calc_forces(&self, p1: &Particle, p2: &Particle) -> Vect2D;
}

pub struct Coulomb
{
    pub k: f64
}
pub struct LenardJones
{
    pub epsilon: f64,
    pub sigma: f64,
}



impl Interaction for Coulomb
{
    fn calc_forces(&self, p1: &Particle, p2: &Particle) -> Vect2D
    {
        let r = &p1.pos - &p2.pos;
        let magnitude = - self.k * p1.charge * p2.charge / (&r * &r);
        let vect = &r.point_to_vect() / r.norm();
        &vect * magnitude
    }
}
impl Interaction for LenardJones
{
    fn calc_forces(&self, p1: &Particle, p2: &Particle) -> Vect2D {
        let r = &p1.pos - &p2.pos;
        let potencial = (self.sigma / r.norm()).powf(6.0);
        let magnitude = 4.0 * self.epsilon * (12.0 * potencial.powf(2.0) - 6.0 * potencial) / r.norm();
        let vect = &r.point_to_vect() / r.norm();
        &vect * magnitude
    }    
}
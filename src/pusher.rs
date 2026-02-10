use std::intrinsics::powf64;

use crate::vect2d::Vect2D;
use crate::particle::Particle;
use rayon::prelude::*;

pub trait Pusher
{
    fn push(&self, particles: &mut [Particle], forces: &[Vect2D], dt: f64);
}

pub struct SimplePusher;
pub struct VerlePusher;
impl SimplePusher
{
    pub fn new() -> Self
    {
        Self
    }
}
impl Pusher for SimplePusher
{
    fn push(&self, particles: &mut [Particle], forces: &[Vect2D], dt: f64)
    {
        particles.par_iter_mut().enumerate().for_each(|(i, particle_i)| {
            particle_i.vel = &particle_i.vel + &(&(&forces[i] / particle_i.mass) * dt);
            particle_i.pos = &particle_i.pos + &(&particle_i.vel * dt).vect_to_point();
        })
        // for (i, particle) in particles.iter_mut().enumerate()
        // {
        //     let acceleration = &forces[i] / particle.mass;
        //     particle.vel = &particle.vel + &(&acceleration * dt);
        //     particle.pos = &particle.pos + &(&particle.vel * dt).vect_to_point();
        // }
    }
}

// сделать пушер Верле
impl Pusher for VerlePusher
{
    fn push(&self, particles: &mut [Particle], forces_cur: &[Vect2D], forces_next: &[Vect2D], dt: f64) {
        particles.par_iter_mut().enumerate().for_each(|(i, particle_i)| {
            particle_i.pos = &particle_i.pos + &(&particle_i.vel * dt) + &((&forces_cur[i] / particle_i.mass) * (0.5 * dt.powf(2.0)));
            particle_i.vel = &particle_i.vel + &(&(&(&forces_cur[i] + &forces_next[i]) / particle_i.mass) * (dt/2.0));
        })
    }
}
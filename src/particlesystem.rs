use std::fs::OpenOptions;
use std::io::{BufWriter, Write};
use rand::Rng;
use rand_distr::{Normal, Distribution};
use rayon::prelude::*;
use crate::pusher::Pusher;
use crate::particle::Particle;
use crate::vect2d::{Vect2D, Point2D};
use crate::iteraction::Interaction;
use crate::saver::SimData;

pub struct Grid2DConfig
{
    pub dx: f64,        // линейный размер ячейки
    pub nx: usize,      // число ячеек по оси х
    pub ny: usize,      // число ячеек по оси у
}
pub struct ParticleSystem<'a, T, U>
where T: Interaction, U: Pusher
{
    pub particles: Vec<Particle>,
    pub current_time: f64,
    pub time: f64,
    pub dt: f64,
    pub config: &'a Grid2DConfig,
    pub potencial: T,
    pub pusher: U,
    pub forces: Vec<Vect2D>,
}
impl Grid2DConfig
{
    pub fn new(dx: f64, nx: usize, ny:usize) -> Self
    {
        Self{dx:dx, nx:nx, ny:ny}
    }
}

impl<'a, T, U> ParticleSystem<'a, T, U>
where T: Interaction, U: Pusher
{
    fn new(config: &'a Grid2DConfig, dt:f64, time: f64, potential: T, pusher: U) -> Self // создание каркаса системы, чисто внутренняя функция
    {
        Self{particles: Vec::new(), current_time: 0.0, time:time, dt: dt, config:config, potencial:potential, pusher:pusher ,forces: Vec::new()}
    }
    fn addparticle(&mut self, particle: Particle) // добавление в систему частицы, заодно выделяет место под силы
    {
        self.particles.push(particle);
        self.forces.push(Vect2D::default());
    }
    pub fn create(config: &'a Grid2DConfig, time: f64, dt:f64, potential: T, pusher: U, particle_data: &[(f64, usize)]) -> Self
    {
        // particle_data - через структуру
        // сделать отдельно равномерное заполнение (на пустоты пофиг)
        // сделать термолизацию начальную (не по максвеллу)
        let mut system = ParticleSystem::new(&config,dt,time,potential,pusher);
        let mut rng = rand::thread_rng();
        let min_distance = 0.1;
        let max_attemps: usize = 10;
        let max_particles = ((config.dx / min_distance) as usize).pow(2);
        for &(_, nppc) in particle_data
        {
            if nppc > max_particles
            {
                panic!("nppc = {}, превышаем максимум частиц ({}) при min_distance = {}", nppc, max_particles, min_distance);
            }
        }
        for cell_x in 0..config.nx
        {
            for cell_y in 0..config.ny
            {
                let cell_x0 = cell_x as f64 * config.dx;
                let cell_y0 = cell_y as f64 * config.dx;
                let mut existing_pos: Vec<Point2D> = Vec::new();
                for &(mass, nppc) in particle_data
                {
                    for _ in 0..nppc
                    {
                        let mut is_placed = false;
                        for attempt in 0..max_attemps
                        {
                            let x = cell_x0 + rng.gen_range(0.0..1.0) * config.dx;
                            let y = cell_y0 + rng.gen_range(0.0..1.0) * config.dx;
                            let new_pos = Point2D::new(x, y);
                            let mut valid_pos = true;
                            for pos in &existing_pos
                            {
                                let dx = x - pos.x;
                                let dy = y - pos.y;
                                if dx * dx + dy * dy < min_distance
                                {
                                    valid_pos = false;
                                    break;
                                }
                            }
                            if valid_pos
                            {
                                existing_pos.push(new_pos);
                                let particle = Particle::new(mass, existing_pos[existing_pos.len()-1].clone());
                                system.addparticle(particle);
                                is_placed = true;
                                break;
                            }
                        }
                        if !is_placed
                        {
                            panic!("Не удалось разместить частицы");
                        }
                    }
                }
            }
        }
        system
    }
    fn calculateforces(&mut self)
    {
        let n = self.particles.len();
        let lx = self.config.dx * self.config.nx as f64;
        let ly = self.config.dx * self.config.ny as f64;
        let shifts = [
            (-lx, -ly), (-lx, 0.0), (-lx, ly),
            (0.0, -ly),             (0.0, ly),
            (lx, -ly),  (lx, 0.0),  (lx, ly)
        ];
        let particles = &self.particles;
        self.forces.par_iter_mut().enumerate().for_each(|(i,force_i)| {
            let mut force = Vect2D::default();
            let particle_i = &particles[i];
            for j in 0..particles.len()
            {
                if i == j {continue;}
                let particle_j = &particles[j];
                force = &force + &self.potencial.calc_forces(particle_i, particle_j);
                for (shift_x, shift_y) in shifts
                {
                    let virtual_x = particle_j.pos.x + shift_x;
                    let virtual_y = particle_j.pos.y + shift_y;
                    force = &force + &self.potencial.calc_forces(particle_i, &Particle::new(particle_j.mass,
                                                            Point2D::new(virtual_x, virtual_y)));
                }
            }
            *force_i = force;
        });
    }
    fn remove_drif(&mut self)
    {
        let mut total_momentum = Vect2D::default();
        let mut total_mass = 0.0;
        for particle in &self.particles
        {
            total_momentum = &total_momentum + &(particle.mass * &particle.vel);
            total_mass = total_mass + particle.mass;
        }
        let drift_velicity = &total_momentum / total_mass;
        for particle in &mut self.particles
        {
            particle.vel = &particle.vel - &drift_velicity;
        }
    }
    pub fn maxvell_create(config: &'a Grid2DConfig, time: f64, dt: f64, potential: T, pusher: U, particle_data: &[(f64, usize, f64)]) -> Self
    {
        let mut system = ParticleSystem::new(&config, dt, time, potential, pusher);
        let mut rng = rand::thread_rng();
        let min_distance = 0.1;
        let max_attemps: usize = 10;
        let max_particles = ((config.dx / min_distance) as usize).pow(2);
        for &(_, nppc, __) in particle_data {if nppc > max_particles
            {panic!("nppc = {}, превышаем максимум частиц ({}) при min_distance = {}", nppc, max_particles, min_distance);}}
        for cell_x in 0..config.nx
        {
            for cell_y in 0..config.ny
            {
                let cell_x0 = cell_x as f64 * config.dx;
                let cell_y0 = cell_y as f64 * config.dx;
                let mut existing_pos: Vec<Point2D> = Vec::new();
                for &(mass, nppc, temperature) in particle_data
                {
                    let sigma = (temperature / mass).sqrt();
                    let normal = Normal::new(0.0, sigma).unwrap();
                    for _ in 0..nppc
                    {
                        let mut is_placed = false;
                        for attempt in 0..max_attemps
                        {
                            let x = cell_x0 + rng.gen_range(0.0..1.0) * config.dx;
                            let y = cell_y0 + rng.gen_range(0.0..1.0) * config.dx;
                            let new_pos = Point2D::new(x, y);
                            let mut valid_pos = true;
                            for pos in &existing_pos
                            {
                                let dx = x - pos.x;
                                let dy = y - pos.y;
                                if dx * dx + dy * dy < min_distance
                                {
                                    valid_pos = false;
                                    break;
                                }
                            }
                            if valid_pos
                            {
                                existing_pos.push(new_pos);
                                let vx = normal.sample(&mut rng);
                                let vy = normal.sample(&mut rng);
                                let particle = Particle::new_vel(mass, existing_pos[existing_pos.len()-1].clone(),
                                 Vect2D::new(vx, vy));
                                system.addparticle(particle);
                                is_placed = true;
                                break;
                            }
                        }
                        if !is_placed
                        {
                            panic!("Не удалось разместить частицы");
                        }
                    }
                }
            }
        }
        system.remove_drif();
        system
    }
    fn push(&mut self)
    {
        self.pusher.push(&mut self.particles, &self.forces, self.dt);
    }
    fn apply_periodic_boundaries(&mut self)
    {
        let lx = self.config.dx * self.config.nx as f64;
        let ly = self.config.dx * self.config.ny as f64;
        self.particles.par_iter_mut().for_each(|particle| {
            particle.pos.x = particle.pos.x.rem_euclid(lx);
            particle.pos.y = particle.pos.y.rem_euclid(ly);
        })
    }
    pub fn simulate(&mut self, output_file: &str, save_interval: usize) -> Result<(), std::io::Error>
    {
        let steps = (self.time / self.dt) as usize;
        let max_time = self.dt * steps as f64;
        if max_time != self.time {println!("Время было заменено с {} на {}", self.time, max_time)}
        println!("Старт симуляции");
        println!("Время симуляции {:.2e} (заданное было {:.2e}), временное разрешение: {:.3e}", max_time, self.time, self.dt);
        println!("Сетка: размер X:Y = {}:{}, размер ячейки: {:.3e}", self.config.nx, self.config.ny, self.config.dx);
        println!("Число частиц всего: {}", self.particles.len());
        let file = OpenOptions::new().write(true).create(true).truncate(true).open(output_file)?;
        let mut writer = BufWriter::new(file);
        let metadata = serde_json::json!({
            "total_steps": steps,
            "dt": self.dt,
            "dx": self.config.dx,
            "cellnum_x": self.config.nx,
            "cellnum_y": self.config.ny,
            "num_particles": self.particles.len(),
            "type": "metadata"
        });
        writeln!(writer, "{}", serde_json::to_string(&metadata)?)?;
        for step in 0..steps
        {
            self.calculateforces();
            self.push();
            self.current_time = self.current_time + self.dt;
            if step % (steps / 10).max(1) == 0
            {
                let progress = ((step) as f64 / steps as f64) * 100.0;
                println!("Выполнено: [{:.3}%], T = {:.2e}", progress, self.current_time);
                if step % save_interval == 0
                {
                    let simdata = self.create_save_data();
                    writeln!(writer, "{}", serde_json::to_string(&simdata)?)?;
                    writer.flush()?;
                    println!("Сохранение");
                }
            } 
        }
        let simdata = self.create_save_data();
        writeln!(writer, "{}", serde_json::to_string(&simdata)?)?;
        writer.flush()?;
        Ok(())
    }
    pub fn create_save_data(&self) -> SimData
    {
        let lx = self.config.dx * self.config.nx as f64;
        let ly = self.config.dx * self.config.ny as f64;
        let time = self.current_time;
        let particles = self.particles.clone();
        SimData{lx:lx, ly:ly, time:time, particles:particles}
    }
}

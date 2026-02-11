mod vect2d;
mod particle;
mod iteraction;
mod pusher;
mod particlesystem;
mod saver;
// mod potentiallib;
use std::{time::{Duration, Instant}};


fn main() {
    // println!("Hello, world!");
    // let mut a = vect2d::Vect2D{x:5.0,y:5.0};
    // println!("отображение вектора {}", &a);
    // let mut b = vect2d::Point2D{x:5.0, y:5.0};
    // println!("отображение точки {}", &b);

    // let mut part1 = particle::Particle::new(5.0, vect2d::Point2D::new(5.0, 5.0));
    // let mut part2 = particle::Particle::new(5.0, vect2d::Point2D::new(0.0, 0.0));
    // println!("положение первой: {}", &part1.pos);
    // println!("положение второй: {}", &part2.pos);
    // println!("масса второй {}", part2.mass);
    // println!("заряд второй {}", part2.charge);
    // println!("кулоновское взаимодействие (1ая на 2ую)");
    // let potential = iteraction::Coulomb{k: 1.0};
    // let mut force = potential.calc_forces(&part1, &part2);
    // println!("{}", &force);

    // println!("изменяем заряды на 1 и -1 соответственно");
    // part1.charge = 1.0;
    // part2.charge = -1.0;
    // println!("заряд первой {}", part1.charge);
    // println!("заряд второй {}", part2.charge);
    // println!("кулоновское взаимодействие (1ая на 2ую)");
    // let mut force = potential.calc_forces(&part1, &part2);
    // println!("{}", &force);
    // println!("Создание потенциала взаимодействия");
    // let l_j = iteraction::LenardJones{epsilon:2.0, sigma: 0.2};
    // println!("Создание системы");
    // let pusher = pusher::SimplePusher::new();
    // let conf = particlesystem::Grid2DConfig::new(10.0, 1, 1);
    // let part_data = [(1.0, 100)];
    // let time = 100.0;
    // let mut syst = particlesystem::ParticleSystem::create(&conf,time, 1.0, l_j, pusher, &part_data);
    // println!("число частиц {}", syst.particles.len());
    // println!("число сил {}", syst.forces.len());
    // for i in 0..syst.particles.len()
    // {
    //     println!("{}:положение: {}", i, &syst.particles[i].pos);
    //     println!("{}:сила: {}", i, &syst.forces[i]);
    // }
    // println!("Отображение частицы");
    // println!("{}", &part1);
    // println!("Взамодействие через потенциал ленарда-джонса");
    // let lenardjones = iteraction::LenardJones{epsilon: 1.0, sigma: 0.05};
    // force = lenardjones.calc_forces(&part1, &part2);
    // println!("{}", &force);
    // println!("x:{}, y:{}", force.x, force.y);
    // println!("\n\n<---!!!--->\n");
    // println!("Возвращаемся к системе");
    // for i in 0..syst.particles.len()
    // {
    //     println!("{}:положение: {}", i, &syst.particles[i].pos);
    //     println!("{}:скорость: {}", i, &syst.particles[i].vel);
    //     println!("{}:сила: {}", i, &syst.forces[i]);
    // }
    // println!("Считаем силы");
    // syst.calculateforces();
    // for i in 0..syst.particles.len()
    // {
    //     println!("{}:положение: {}", i, &syst.particles[i].pos);
    //     println!("{}:скорость: {}", i, &syst.particles[i].vel);
    //     println!("{}:сила: {}", i, &syst.forces[i]);
    // }
    // println!("Шаг по времени");
    // syst.push();
    // for i in 0..syst.particles.len()
    // {
    //     println!("{}:положение: {}", i, &syst.particles[i].pos);
    //     println!("{}:скорость: {}", i, &syst.particles[i].vel);
    //     println!("{}:сила: {}", i, &syst.forces[i]);
    // }




    // все что выше было проверено, компилируется и работает
    // теперь проверим задается ли начальный импульс у частицы, а также происходит ли симуляция


    // let potential = iteraction::LenardJones{epsilon: 1.0, sigma: 3.0};
    // let pusher = pusher::SimplePusher::new();
    // let config = particlesystem::Grid2DConfig::new(5.0, 5, 5);
    // let part_data = [(1.0, 1, 0.5)];
    // let time = 1e-1;
    // let dt = 1e-6;
    // let mut system = particlesystem::ParticleSystem::maxvell_create(&config, time,
    //     dt, potential, pusher, &part_data);

    // let output_file = "exemple.ndjson";
    // let save_interval: usize = 100;
    let mut durations = [Duration::default(); 5];

    for i in 0..5 {
        let potential = iteraction::LenardJones{epsilon: 1.0, sigma: 3.0};
        let pusher = pusher::SimplePusher::new();
        let config = particlesystem::Grid2DConfig::new(5.0, 5, 5);
        let part_data = [(1.0, 1, 0.5)];
        let time = 1e-1;
        let dt = 1e-6;
        let mut system = particlesystem::ParticleSystem::maxvell_create(&config, time,
            dt, potential, pusher, &part_data);
        let output_file = "exemple.ndjson";
        let save_interval: usize = 100;
        
        let start = Instant::now();
        system.simulate(output_file, save_interval);
        let duration = start.elapsed();
        durations[i] = duration;
    }
    println!("durations of simulations: save_interval = 100, time=1e-1, dt=1e-6, part_data=[(1.0, 1, 0.5)]");
    for i in 0..5 {
        println!("duration: {:?}", durations[i]);
    }
}

// залей все фигню на гитхаб, сделай ассоцированные типы для вектора и точки
// для полностью адресной арифметики
//duration: 9.079760721s
// duration: 7.531280302s
// duration: 7.064175937s
// duration: 6.8950708s
// duration: 6.849452817s
// для copy арифметики (не copy только vec<Particle>, Particle, Vect2D, Point2D - copy типы)
//duration: 8.876638253s
// duration: 8.900980672s
// duration: 8.550667815s
// duration: 8.487186972s
// duration: 8.478270549s
// решение - использовать copy для векторов, с частицами и их массивами работать через адреса
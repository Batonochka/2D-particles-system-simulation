use std::{fmt::Display, ops::{Add, Mul, Sub, Div}};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default)]   
pub struct Vect2D
{
    pub x: f64,
    pub y: f64,
}
/// сделать alias
pub type Point2D = Vect2D;

impl Display for Vect2D
{
    fn fmt(&self, f: & mut std::fmt::Formatter) -> std::fmt::Result
    {
        write!(f, "[")?;
        write!(f, "{:.2}", self.x)?;
        write!(f, " {:.2}", self.y)?;
        write!(f, "]")?;
        Ok(())
    }
}
// имплиментируем трейт Display для вывода, синтаксис для рахных структур - разный
impl Add for Vect2D
{
    type Output = Vect2D;
    fn add(self, rhs: Vect2D) -> Self::Output
    {
        Vect2D{x: self.x + rhs.x,
                y: self.y + rhs.y}
    }
}
// имплиментировали операции сложения
impl Mul for Vect2D
{
    type Output = f64;
    fn mul(self, rhs: Vect2D) -> Self::Output
    {
        self.x * rhs.x + self.y * rhs.y
    }
}
impl Mul<Vect2D> for f64
{
    type Output = Vect2D;
    fn mul(self, rhs: Vect2D) -> Self::Output {
        Vect2D{x: self * rhs.x,
        y: self * rhs.y}
    }
}
impl Mul<f64> for Vect2D
{
    type Output = Vect2D;
    fn mul(self, rhs: f64) -> Self::Output {
        rhs * self
    }
}
// имплементировали операции умножения (скалярного, числа на структуру, структуры на число)
impl Sub for Vect2D
{
    type Output = Vect2D;
    fn sub(self, rhs: Vect2D) -> Self::Output
    {
        Vect2D{x: self.x - rhs.x,
               y: self.y - rhs.y}
    }
}
// имплементировали вычитание
impl Div<f64> for Vect2D
{
    type Output = Vect2D;
    fn div(self, rhs:f64) -> Self::Output
    {
        Vect2D::new(self.x/rhs, self.y/rhs)
    }
}
impl Vect2D
{
    pub fn norm(&self) -> f64
    {
        (self.x * self.x + self.y * self.y).sqrt()
    }
    pub fn new(x:f64, y:f64) -> Self
    {
        Self{x:x, y:y}
    }
}
// создание, норма и переходы друг в друга
// impl Clone for Vect2D
// {
//     fn clone(&self) -> Self {
//         Self { x:self.x, y: self.y}
//     }
// }
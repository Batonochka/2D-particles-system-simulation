use std::{fmt::Display, ops::{Add, Mul, Sub, Div}};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Copy, Clone, Debug, Default)]
pub struct Point2D
{
    pub x: f64,
    pub y: f64,
}
/// сделать alias

#[derive(Serialize, Deserialize, Copy, Clone, Debug, Default)]   
pub struct Vect2D
{ 
    pub x: f64,
    pub y: f64,
}

// impl  Clone for Point2D
// {
//     fn clone(&self) -> Self {
//         Point2D::new(self.x, self.y)
//     }    
// }


// impl Default for Point2D
// {
//     fn default() -> Self 
//     {
//         Self{x:0.0, y:0.0}
//     }
// }
// impl Default for Vect2D
// {
//     fn default() -> Self
//     {
//         Self{x:0.0, y:0.0}
//     }   
// }
// вводим публичные структуры для 2д объектов (вектор)
// отличия лишь в том где будут использоваться
// в остальном одинаковая реализация
impl Display for &Vect2D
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
impl Display for &Point2D
{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result
    {
        write!(f, "{}", '{')?;
        write!(f, "{:.2}", self.x)?;
        write!(f, " {:.2}", self.y)?;
        write!(f, "{}", '}')?;
        Ok(())
    }
}
// имплиментируем трейт Display для вывода, синтаксис для рахных структур - разный
impl Add for &Point2D
{
    type Output = Point2D;
    fn add(self, rhs: &Point2D) -> Self::Output
    {
        Point2D{x: self.x + rhs.x,
                y: self.y + rhs.y}
    }
}
impl Add for &Vect2D
{
    type Output = Vect2D;
    fn add(self, rhs: &Vect2D) -> Self::Output
    {
        Vect2D{x: self.x + rhs.x,
                y: self.y + rhs.y}
    }
}
// имплиментировали операции сложения
impl Mul for &Point2D
{
    type Output = f64;
    fn mul(self, rhs: &Point2D) -> Self::Output
    {
        self.x * rhs.x + self.y * rhs.y
    }
}
impl Mul<&Point2D> for f64
{
    type Output = Point2D;
    fn mul(self, rhs: &Point2D) -> Self::Output
    {
        Point2D{x:self * rhs.x,
                y:self * rhs.y}
    }
}
impl Mul<f64> for &Point2D
{
    type Output = Point2D;
    fn mul(self, num: f64) -> Self::Output
    {
        Point2D{x: self.x * num,
                y: self.y * num}
    }
}
impl Mul for &Vect2D
{
    type Output = f64;
    fn mul(self, rhs: &Vect2D) -> Self::Output
    {
        self.x * rhs.x + self.y * rhs.y
    }
}
impl Mul<&Vect2D> for f64
{
    type Output = Vect2D;
    fn mul(self, rhs: &Vect2D) -> Self::Output {
        Vect2D{x: self * rhs.x,
        y: self * rhs.y}
    }
}
impl Mul<f64> for &Vect2D
{
    type Output = Vect2D;
    fn mul(self, rhs: f64) -> Self::Output {
        rhs * self
    }
}
// имплементировали операции умножения (скалярного, числа на структуру, структуры на число)
impl Sub for &Point2D
{
    type Output = Point2D;
    fn sub(self, rhs: &Point2D) -> Self::Output
    {
        Point2D{x: self.x - rhs.x,
                y: self.y - rhs.y}
    }
}
impl Sub for &Vect2D
{
    type Output = Vect2D;
    fn sub(self, rhs: &Vect2D) -> Self::Output
    {
        Vect2D{x: self.x - rhs.x,
               y: self.y - rhs.y}
    }
}
// имплементировали вычитание
impl Div<f64> for &Vect2D
{
    type Output = Vect2D;
    fn div(self, rhs:f64) -> Self::Output
    {
        Vect2D::new(self.x/rhs, self.y/rhs)
    }
}
impl Div<f64> for &Point2D
{
    type Output = Point2D;
    fn div(self, rhs:f64) -> Self::Output
    {
        Point2D::new(self.x/rhs, self.y/rhs)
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
    pub fn vect_to_point(&self) -> Point2D
    {
        Point2D::new(self.x, self.y)
    }
}
impl Point2D
{
    pub fn norm(&self) -> f64
    {
        (self.x * self.x + self.y * self.y).sqrt()
    }
    pub fn new(x: f64, y:f64) -> Self
    {
        Self{x:x, y:y}
    }
    pub fn point_to_vect(&self) -> Vect2D
    {
        Vect2D::new(self.x, self.y)
    }
}
// создание, норма и переходы друг в друга
// impl Clone for Vect2D
// {
//     fn clone(&self) -> Self {
//         Self { x:self.x, y: self.y}
//     }
// }
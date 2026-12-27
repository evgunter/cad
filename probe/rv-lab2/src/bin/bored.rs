#![allow(clippy::all, missing_docs)]
//! The first step of 11920's sphere row alone: the ball bored along the rim's axis.
use rvlab::*; use topo::BooleanOp::*; use geom_core::Vec3;
fn main(){ std::panic::set_hook(Box::new(|_|{})); std::thread::Builder::new().stack_size(1<<30).spawn(||{ let ball=fin(sweep::test_support::ball_poled_z(std::f64::consts::SQRT_2,Vec3::new(0.0,0.0,0.0),tol())).unwrap(); let bore=turned_y(&[((0.0,-2.0),0.0),((0.1,-2.0),0.0),((0.1,2.0),0.0),((0.0,2.0),0.0)]).unwrap();
 for a in [0.0,1.1]{ let b=moved(&bore,Vec3::new(1.0,0.0,0.0),a,Vec3::new(0.0,0.0,0.0)).unwrap(); println!("{a}: {}",match run(Subtract,&ball,&b){Ok(x)=>state(&x),Err(e)=>e}); } }).unwrap().join().unwrap(); }

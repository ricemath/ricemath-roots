//! debug
use ricemath_roots::sturm::*;
fn main(){
 let c=[487200i64,399040,146760,55608,5264,-4480,-840,72,16];
 let mut o=[0i128;9];
 println!("{:?}", square_free_part(&c,&mut o)); println!("{:?}",o);
}

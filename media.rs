fn media(a: i32, b: i32, c: i32) -> f32 {
    let result: f32 = (a + b + c) as f32 /3.0;
    result
}
fn main(){
    println!("{:?}", media(2, 4, 9));
}
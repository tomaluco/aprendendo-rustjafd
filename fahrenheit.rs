fn fahrenheit(celsius: f32) -> f32 {
    let result: f32 = (celsius * 1.8) + 32.0;
    result
}
fn main(){
    let celsius: f32 = 15.6;
    println!("{celsius} celsius em fahrenheit é {:?}", fahrenheit(celsius));
}
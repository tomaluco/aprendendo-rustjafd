fn dia(name: &str){
    println!("Que calor, {name}");
}
fn soma(n1: i32, n2: i32) -> i32 {
    let soma = n1 + n2;
    return soma;
}
fn mult(mut n1: i32, mut n2: i32) -> i32 {
    n1 * n2
}
fn tabuada (mut n1: i32) {
    let c: i8;
    for c in 0..11{
        let result: i32 = n1 * c;
        println!("{n1} x {c} = {result}");
    }
}
pub fn principal(){
    let name: &str = "misera";
    dia(name);
    let n1: i32 = 6;
    let n2: i32 = 7;
    println!("a soma dos valores n1 e n2 é {}", soma(n1, n2));
    println!("multiplicados os valores n1 e n2 é {}", mult(n1, n2));
    tabuada(n1);
}
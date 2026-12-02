fn perimetro(width: i32, height: i32) -> i32 {
    let result: i32 = 2*(width+height);
    result
}
//função para receber inputs do teclado
use std::io;
fn ler_linha() -> String {
    let mut entrada = String::new();
    io::stdin()
        .read_line(&mut entrada)
        .expect("Erro ao ler entrada");
    entrada.trim().to_string()
}
fn main(){
    println!("Digite a largura: ");
    let width: i32 = ler_linha()
        //converte o valor recebido pelo teclado no valor da variável
        .parse()
        .expect("Insira um número válido");
    println!("Digite a altura: ");
    let height: i32 = ler_linha()
        .parse()
        .expect("insira um número válido");
    println!("O perímetro do retângulo é: {}", perimetro(width, height));
}

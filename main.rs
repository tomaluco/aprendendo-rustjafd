mod dados_compostos;
mod dados_primitivos;
mod funcoes;
fn main() {
    dados_compostos::compound_data_types();
    dados_primitivos::data_types();
    funcoes::principal();
    let x: i32 = 10; //tipo inteiro signed imutavel
    let y: u32 = 8; //tipo inteiro unsigned, não aceita valores negativos
    let z: f64 = 3.14333;
    let mut p: i32 = 23; //tipo inteiro mutavel
    let nome: String = String::from("tristeza");
    let quero: &str = "quero chorar";
    println!("x é {x}, y é {y}, z é {z} e p é {p}");
    println!("{nome}");
    //mutabilidade
    p = 12;
    println!("p é {p}");
    println!("{quero}");
    {
        let base_calculo = 2;
        let quero = "nao aguento mais essa tristeza :c";
        println!("{quero}");
        p = 200 * base_calculo;
    }
    //quebra pois foi definido para funcionar apenas no escopo acima
    //println!("{base_calculo}");
    println!("{}", p);
    println!("{quero}");
    //shadowing
    let idade = 10;
    //não da pra mudar então cria outra variável e aloca em outro lugar da memória
    let idade = 19;
    println!("{idade} anos");
    const TENTATIVAS: i8 = 10;
    println!("numero de tentativas é {TENTATIVAS}");
    //escopo para printar as outras variáveis de dados primitivos
    {
        let (unum, snum, fnum, arch1, arch2, caractere, b, ah) = dados_primitivos::data_types();
        println!("{unum}, {snum}, {fnum}, {arch1}, {arch2}, {caractere}, {b}, {ah}");
    }
    //escopo para printar as variaveis de dados compostos
    {
        let (string_fixa, string_flex, array1, array2, vetor1, numero, idade, unit) = dados_compostos::compound_data_types();
        println!("{string_fixa}, {string_flex}, {idade}");
        let nu = array1[4] as u8;
        let nm = array2[5];
        let letra = vetor1[3];
        println!("{letra}, {:?}", letra);
        println!("{:?}, {:?}, {:?}", nu, nm, unit);
    }
    //escopo para funcoes
    {
        funcoes::principal();
    }
}

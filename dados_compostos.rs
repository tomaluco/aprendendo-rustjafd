/*
 - &str e String
 - arrays
 - vetores
 - tuplas
 - tupla vazia
*/
pub fn compound_data_types() -> (&'static str, String, [i32; 5], [i32; 10], Vec<char>, char, i8, ()) {
    let string_fixa: &str = "vivas paña";
    let mut string_flex: String = String::from("porran");
    string_flex.push('s');
    //arrays
    let array1: [i32; 5] = [1, 2, 3, 4, 5];
    let numero = array1[4] as u8;
    println!("{:?}", numero);
    let array2 = [0; 10];
    //vetores
    let vetor1: Vec<char> = vec!['a', 'b', 'c', 'd', 'e'];
    let numero = vetor1[3];
    //tuplas
    let merda: (&'static str, &'static str, &'static str, i8) = ("Nome", "Yuna", "Idade", 24);
    let idade = merda.3;
    //desestruturação de tuplas

    let unit: () = ();
    println!("{:?}", unit);
    //variaveis que retornariam a main quando chamadas
    (string_fixa, string_flex, array1, array2, vetor1, numero, idade, unit)
}

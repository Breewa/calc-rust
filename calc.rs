fn main()
{
    let mut a: f64 = 0.0;
    let mut b: f64 = 0.0;
    let mut resultado: f64 = 0.0;
    let mut local: u8 = 0;
    let mut i: usize = 0;
    let mut simbolo: char = '\0';
    let mut conta2 = false;

    let frase: String = std::env::args().skip(1).collect();

    if frase == "--help"
    {
        help();
    }

    let leitor: Vec<char> = frase.chars().collect();
    let tamanho: usize = leitor.len();

    if tamanho == 0
    {
        println!("type 'calc --help' for information of how to use this program");
        std::process::exit(1);
    }

    ler(&mut a, &mut simbolo, &mut local, &mut i, tamanho, &leitor, &mut conta2);
    trocar(&mut simbolo, &leitor, &mut local, &mut i, tamanho);
    ler(&mut b, &mut simbolo, &mut local,  &mut i, tamanho, &leitor, &mut conta2);
    terminar(a, b, &mut resultado, simbolo);
    println!("{resultado}");
}

fn ler(a: &mut f64, simbolo: &mut char, local: &mut u8, i: &mut usize, tamanho: usize, leitor: &Vec<char>, conta2: &mut bool)
{
    let mut ativo = false;
    let mut inicial = true;
    let mut menos = false;
    let mut ponto = false;
    let mut valor: f64 = 10.0;

    while *i < tamanho
    {

        if inicial && !menos && leitor[*i] == '-'
        {
            ativo=true;
            menos=true;
            *i+=1;
            continue;
        }

        if inicial && menos && leitor[*i] == '-'
        {
            menos=false;
            *i+=1;
            continue; 
        }

        if !inicial && !ponto && leitor[*i] == '.'
        {
            ponto=true;
            *i+=1;
            continue;
        }

        if !inicial && (leitor[*i] == '-' || leitor[*i] == '+' || leitor[*i] == '*' || leitor[*i] == '/')
        {
            if *conta2
            {
                println!("This calculator cannot do more than 1 accout at a time");
                println!("Type 'calc --help' for information");
                std::process::exit(1);
            }
            *conta2=true;
            if menos {*a*=-1.0}
            *simbolo=leitor[*i];
            *i+=1;
            return;
        }

        if leitor[*i] >= '0' && leitor[*i] <= '9'
        {
            inicial=false;
            conta(a, leitor, i, &mut valor, ponto);
            *i+=1;
            continue;
        }

        if !*conta2 && !ativo && (leitor[*i] >= 'a' && leitor[*i] <= 'z' || leitor[*i] >= 'A' && leitor[*i] <= 'Z')
        {
            ler2(leitor, i, tamanho, local);
        }

        *local=2;
        erro(leitor, local, i);
    }
    if inicial {*local=3; erro(leitor, local, i);}
    if menos {*a*=-1.0;}
}

fn trocar(simbolo: &mut char, leitor: &Vec<char>, local: &mut u8, i: &mut usize, tamanho: usize)
{
    loop
    {
        if *i >= tamanho
        {
            *local=1;
            erro(leitor, local, i);
        }

        if *simbolo == '/' || *simbolo == '*'
        {
            return;
        }

        if *simbolo == '-' && leitor[*i] == '-'
        {
            *simbolo='+';
            *i+=1;
            continue;
        }

        if *simbolo == '+' && leitor[*i] == '-'
        {
            *simbolo='-';
            *i+=1;
            continue;
        }

        if leitor[*i] >= '0' && leitor[*i] <= '9'
        {
            return;
        }
    
        *local=2;
        erro(leitor, local, i);
    }
}

fn conta(a: &mut f64, leitor: &Vec<char>, i: &mut usize, valor: &mut f64, ponto: bool)
{
    if ponto
    {
        *a = *a + ((leitor[*i] as u8 - b'0') as f64 / *valor);
        *valor*=10.0;
    }
    else
    {
        *a = *a * 10.0 + (leitor[*i] as u8 - b'0') as f64;
    }
}

fn ler2(leitor: &Vec<char>, i: &mut usize, tamanho: usize, local: &mut u8)
{
    let mut frase = String::new();
    let mut voltas: usize = 0;

    if tamanho > 5
    {
        *local = 4;
        erro(leitor, local, i);
    }

    while *i < tamanho && voltas < 5
    {
        frase.push(leitor[*i]);
        *i+=1;
        voltas+=1;
    }
    frase = frase.to_uppercase();
    tipos(&frase);
}

fn tipos(frase: &String)
{
    if frase == "I8" {println!("{}", i8::MAX); fim();}
    if frase == "I16" {println!("{}", i16::MAX); fim();}
    if frase == "I32" {println!("{}", i32::MAX); fim();}
    if frase == "I64" {println!("{}", i64::MAX); fim();}
    if frase == "I128" {println!("{}", i128::MAX); fim();}

    if frase == "U8" {println!("{}", u8::MAX); fim();}
    if frase == "U16" {println!("{}", u16::MAX); fim();}
    if frase == "U32" {println!("{}", u32::MAX); fim();}
    if frase == "U64" {println!("{}", u64::MAX); fim();}
    if frase == "U128" {println!("{}", u128::MAX); fim();}

    if frase == "F32" {println!("{}", f32::MAX); fim();}
    if frase == "F64" {println!("{}", f64::MAX); fim();}

    if frase == "ISIZE" {println!("{}", isize::MAX); fim();}
    if frase == "USIZE" {println!("{}", usize::MAX); fim();}
    
    println!("Error, invalid type");
    std::process::exit(1);
}

fn terminar(a: f64, b: f64, resultado: &mut f64, simbolo: char) -> f64
{
    if simbolo == '+' {*resultado = a + b;}
    if simbolo == '-' {*resultado = a - b;}
    if simbolo == '*' {*resultado = a * b;}
    if simbolo == '/' {*resultado = a / b;}
    return *resultado;
}

fn help() -> !
{ 
    println!("This calculator can only do 1 calculation per time");
    println!("+ -> for additions\n- -> for subtractions\n* -> for multiplications\n/ -> for divisions");
    println!("The correct format to use this program is for example: 'calc 13+2'");
    std::process::exit(0);
}

fn erro(leitor: &Vec<char>, local: &mut u8, i: &mut usize) -> !
{
    if *local == 1
    {
        println!("Error, calculation not terminated insuficient characters given");
        println!("Type 'calc --help' for information of how to use this program");
    }

    if *local == 2
    {
        println!("Error, invalid character found '{}'", leitor[*i]);
    }

    if *local == 3
    {
        println!("Error, last value not set\nType 'calc --help' for information of how to use this program");
    }

    if *local == 4
    {
        println!("Error, invalid type");
    }

    std::process::exit(1);
}

fn fim() -> !
{
    //esta função está aqui majoritariamente para terminar o programa em locais expecificos para fins de debug :)

    std::process::exit(0);
}

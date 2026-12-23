use std::io::stdin;

use image::ImageReader;

fn main() {
    let mut image_path = String::new(); 
    let mut image_clean_path = String::new();

    println!("Informe o caminho do arquivo:");
    let _ = stdin().read_line(&mut image_path);

    let reader = match ImageReader::open(&image_path.trim()) {
        Ok(reader) => reader,
        Err(error) => { return eprintln!("Erro ao abrir o arquivo de imagem: {error}") }
    };

    let image = match reader.decode() {
        Ok(image) => image,
        Err(error) => { return eprintln!("Erro ao fazer a docodificacao da imagem: {error}") }
    };

    println!();

    println!("Informe o caminho final do arquivo");
    let _ = stdin().read_line(&mut image_clean_path);

    let _ = image.save(image_clean_path.trim());
}

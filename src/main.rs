mod app;
use app::App;
use winit::event_loop::{EventLoop, ControlFlow};
use std::path::Path;
use std::{io, fs};
use image::RgbaImage;

fn main() { 
    let mut arguments = Vec::new();

    for arg in std::env::args().skip(1){
        arguments.push(String::from(&arg));
    }

    if arguments.len() == 0{
        eprintln!("Укажите аргумент");
        return; 
    }
    
    let full_path = Path::new(&arguments[0]); // полный путь к изображению 
    let img = image::open(full_path)
                .expect("Не удалось открыть изображение")
                .to_rgba8(); // пробуем открыть изображение
    println!("Размер: {}x{}", img.width(), img.height());
    let file_name = full_path.file_name().and_then(|s| s.
                    to_str()).unwrap().to_string(); // извлекаем название изображения с расширением
   
    // создаем список изображений в каталоге
    let mut image_list = Vec::new();
    if let Some(img_folder) = full_path.parent(){
        match fs::read_dir(img_folder){
            Ok(entries) => 
                for entry in entries{
                    match entry{
                        Ok(e) => {
                            match e.file_type(){
                                Ok(f) => {
                                    if let Some(ext) = e.path().extension() {
                                        let ext = ext.to_string_lossy().to_lowercase();
                                        if matches!(ext.as_str(), "jpg" | "jpeg" |
                                                //"png" | "bmp" | "gif" | "webp") {
                                                "png" | "bmp" | "webp") {
                                            match e.path().into_string(){
                                                Ok(image_name) => image_list.push(image_name),
                                                Err(err) => eprintln!("Ошибка. Название файла не является валидным UTF-8 {:?}", err)
                                            }
                                        }
                                    }
                                },
                                Err(err) => eprintln!("Ошибка чтения типа файла {}", err),
                            }
                        },
                        Err(err) => eprintln!("Ошибка чтения файла {}", err),
                    }
                }
            Err(err) => eprintln!("не удалось прочитать каталог {}: {}", img_folder.display(), err)
        }
    } 
    image_list.sort();
    //for i in &image_list{ println!("{}", i); }

    let event_loop = EventLoop::new().unwrap();
    let mut app = App::new(img,
                           full_path.to_str().unwrap().to_owned(),
                           image_list);

    event_loop.set_control_flow(ControlFlow::Wait);
    event_loop.run_app(&mut app);
}

mod app;
use app::App;
use winit::event_loop::{EventLoop, ControlFlow};
use std::path::{Path, PathBuf};
use std::{io, fs};
use image::RgbaImage;

fn get_img_index(name: &str, list: &Vec<String>) -> u32{
    for i in 0..list.len(){
        if list[i] == name{
            return i as u32;
        }
    }
    return 0
}

fn get_img_list(dir: &Path) -> Vec<String>{
    let mut list: Vec<String> = Vec::new();
    match fs::read_dir(dir){
        Ok(entries) => 
            for entry in entries{
                match entry{
                    Ok(e) => {
                        let path = e.path();
                        if let Some(ext) = path.extension() {
                            let ext = ext.to_string_lossy().to_lowercase();
                            if matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "bmp" | "gif" | "webp") {
                                match e.path().into_string(){
                                    Ok(image_name) => list.push(image_name),
                                    Err(err) => eprintln!("Ошибка. Название файла не является валидным UTF-8 {:?}", err)
                                }
                            }
                        }
                    },
                    Err(err) => eprintln!("Ошибка чтения файла {}", err),
                }
            }
        Err(err) => eprintln!("не удалось прочитать каталог {}: {}", dir.display(), err)
    }
    list.sort();
    return list
}

fn main() { 
    let mut arguments = Vec::new();
    let mut image_list: Vec<String> = Vec::new();

    for arg in std::env::args().skip(1){
        arguments.push(String::from(&arg));
    }

    if arguments.len() == 0{
        eprintln!("Укажите аргумент");
        return; 
    }

    
    let mut full_path = PathBuf::from(&arguments[0]); // полный путь к изображению 
    if arguments.len() == 1{
        if let Some(img_folder) = full_path.parent(){
            if !img_folder.as_os_str().is_empty(){
                //println!("Парсим из ссылки каталог {}", img_folder.display());
                image_list = get_img_list(img_folder);
            } else {
                let mut this_dir = std::env::current_dir().unwrap();
                //println!("Парсим извлеченный каталог {}", this_dir.display());
                image_list = get_img_list(this_dir.as_path());
                full_path = this_dir.join(full_path);
            }
        } else {
            //println!("Каталог не открывается, сохраняем одно изображение в список");
            image_list.push(full_path.to_str().unwrap().to_owned()); 
        } 
    } else if arguments.len() > 1{
        for i in 0..arguments.len(){
            //println!("получаем список из агрументов");
            let new_img = Path::new(&arguments[i]);
            image_list.push(new_img.to_str().unwrap().to_owned()); // список изображений из аргентов
        }
    }
    
    if image_list.len() == 0 {
        eprintln!("Ошибка: каталог пуст, изображение не найдено!");
        return
    }
     
    let img_index: u32 = get_img_index(full_path.to_str().unwrap(), &image_list);

    let event_loop = EventLoop::new().unwrap();
    let mut app = App::new(image_list, img_index);

    event_loop.set_control_flow(ControlFlow::Wait);
    event_loop.run_app(&mut app);
}

mod app;
use app::App;
use winit::event_loop::{EventLoop, ControlFlow};
use std::path::Path;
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

fn get_img_list(dir: &Path, list: &mut Vec<String>) -> io::Result<()>{
    if dir.is_dir(){
        //println!("это каталог");
        for entry in fs::read_dir(dir)?{
            //println!("извлекаем изображение");
            let entry = entry?;
            let path = entry.path();
            if let Some(ext) = path.extension() {
                let ext = ext.to_string_lossy().to_lowercase();
                if matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "bmp" | "gif" | "webp") {
                    match path.into_string(){
                        Ok(image_name) => list.push(image_name),
                        Err(err) => eprintln!("Ошибка. Название файла не является валидным UTF-8 {:?}", err)
                    }
                }
            }
        }
    }
    Ok(())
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

    
    let full_path = Path::new(&arguments[0]); // полный путь к изображению 
    if arguments.len() == 1{
        if let Some(img_folder) = full_path.parent(){
            if !img_folder.as_os_str().is_empty(){
                //println!("Парсим из ссылки каталог {}", img_folder.display());
                get_img_list(img_folder, &mut image_list);
            } else {
                //println!("Парсим извлеченный каталог {}", img_folder.display());
                let this_dir = std::env::current_dir().unwrap();
                get_img_list(this_dir.as_path(), &mut image_list);
            }
        } else {
            //println!("Каталог не открывается, сохраняем одно изображение в список");
            image_list.push(full_path.to_str().unwrap().to_owned()); 
        } 
    } else if arguments.len() > 1{
        for i in 0..arguments.len(){
            //println!("получаем список из агрументов");
            let new_img = Path::new(&arguments[i]);
            image_list.push(new_img.to_str().unwrap().to_owned()); // списко изображений из аргементов
        }
    }
     
    image_list.sort();
    let img_index: u32 = get_img_index(full_path.to_str().unwrap(), &image_list);

    //println!("Список:");
    //for i in &image_list{ println!("{}", i); }

    let event_loop = EventLoop::new().unwrap();
    let mut app = App::new(image_list, img_index);

    event_loop.set_control_flow(ControlFlow::Wait);
    event_loop.run_app(&mut app);
}

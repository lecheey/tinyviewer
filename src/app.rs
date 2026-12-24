use winit::event::{WindowEvent, KeyEvent, ElementState, MouseScrollDelta, MouseButton};
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};
use winit::application::ApplicationHandler;
use winit::keyboard::{PhysicalKey, KeyCode};
use winit::dpi::{LogicalSize, PhysicalSize};
use softbuffer::{Context, Surface};
use std::num::NonZeroU32;
use std::sync::Arc;
use image::{RgbaImage, imageops};

//#[derive(Default)]
pub struct App{
    window: Option<Arc<Window>>,
    surface: Option<Surface<Arc<Window>, Arc<Window>>>,
    img: RgbaImage,
    backbuffer: Vec<u32>,
    backbuffer_size: (u32, u32),
    needs_fit: bool,
    needs_full_redraw: bool,
    title: String, 
    background_color: u32, 
    zoom: f32,
    offset_x: f32,
    offset_y: f32,
    drag_accum_x: f32,
    drag_accum_y: f32,
    last_cursor: (f32, f32),
    is_dragging: bool,
    img_list: Vec<String>,
}

impl App{
    pub fn new(img: RgbaImage, title: String, img_list: Vec<String>) -> Self{
        Self{
            img: img,
            title: title,
            img_list: img_list,
            window: None,
            surface: None,
            backbuffer: Vec::new(),
            backbuffer_size: (0, 0),
            needs_fit: true,
            needs_full_redraw: true,
            background_color: 0x003B4252,
            zoom: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            drag_accum_x: 0.0,
            drag_accum_y: 0.0,
            last_cursor: (0.0, 0.0),
            is_dragging: false,
        }
    }

    fn set_fullscreen(&mut self, img_w: u32, img_h: u32, win_w: u32, win_h: u32){
        let fit_zoom = (win_w as f32 / img_w as f32).min(win_h as f32 / img_h as f32);
        self.zoom = fit_zoom.min(1.0);
    }

    fn zoom_img(&mut self, zoomType: char, ratio: f32){
        let Some(window) = self.window.clone() else { return };
        let zoom_old = self.zoom;
        self.zoom = (self.zoom * (1.0 + ratio * 0.05)).clamp(0.1, 10.0);
        
        if (self.zoom - zoom_old).abs() < f32::EPSILON {
            //println!("максимальное увеличение");
            return; // зум не изменился — не перерисовываем
        }

        let zoom_old_inv = 1.0 / zoom_old;
        let zoom_new = self.zoom;
        let size = window.inner_size();
        let (w, h) = (size.width, size.height);
        
        match zoomType{
            's' => {
                let (ax, ay) = self.last_cursor;
                self.offset_x = ax - ((ax - self.offset_x) * zoom_old_inv) * zoom_new;
                self.offset_y = ay - ((ay - self.offset_y) * zoom_old_inv) * zoom_new;
            },
            'a' => {
                let ax = w as f32 / 2.0;
                let ay = h as f32 / 2.0;
                self.offset_x = ax - ((ax - self.offset_x) * zoom_old_inv) * zoom_new;
                self.offset_y = ay - ((ay - self.offset_y) * zoom_old_inv) * zoom_new;
            },
            _ => eprintln!("bad zoom type!"),
        }

        self.needs_fit = false;
        self.needs_full_redraw = true;
        window.request_redraw();
    }

    fn clamp_offset(&mut self, w: u32, h: u32){
        let (img_w, img_h) = self.img.dimensions(); // параметры изображения
        let scaled_w = img_w as f32 * self.zoom; // после зума
        let scaled_h = img_h as f32 * self.zoom; // после зума
        let win_w = w as f32; // ширина окна
        let win_h = h as f32; // высота окна

        if scaled_w <= win_w {
            self.offset_x = (win_w - scaled_w) / 2.0; // изображение уже окна — центрируем
        } else {
            self.offset_x = self.offset_x.clamp(win_w - scaled_w, 0.0); // изображение шире окна — не даём выйти за края
        }

        if scaled_h <= win_h {
            self.offset_y = (win_h - scaled_h) / 2.0;
        } else {
            self.offset_y = self.offset_y.clamp(win_h - scaled_h, 0.0);
        }
    }
                
    fn full_redraw(&mut self, w: u32, h: u32) {
        self.backbuffer.resize((w * h) as usize, 0);
        self.clamp_offset(w, h);
    
        let inv_zoom = 1.0 / self.zoom;
        let (img_w, img_h) = self.img.dimensions();
        let img_w_f = img_w as f32;
        let img_h_f = img_h as f32;
        let raw = self.img.as_raw();
        let img_w_usize = img_w as usize;
        let mut idx = 0usize;
    
        for y in 0..h {
            let fy = (y as f32 - self.offset_y) * inv_zoom;
            let row_oob = fy < 0.0 || fy >= (img_h - 1) as f32;
            let y0 = if fy >= 0.0 { (fy.floor() as u32).min(img_h - 1) } else { 0 };
            let y1 = (y0 + 1).min(img_h - 1);
            let y_frac = if fy >= 0.0 { fy - y0 as f32 } else { 0.0 };
            let row0 = y0 as usize * img_w_usize;
            let row1 = y1 as usize * img_w_usize;
    
            let mut last_src_x = u32::MAX;
            let mut last_color = self.background_color;
    
            for x in 0..w {
                let fx = (x as f32 - self.offset_x) * inv_zoom;
    
                let color = if row_oob || fx < 0.0 || fx >= (img_w - 1) as f32 {
                    self.background_color
                } else {
                    let x0 = (fx.floor() as u32).min(img_w - 1);
                    let x1 = (x0 + 1).min(img_w - 1);
                    let x_frac = fx - x0 as f32;
    
                    // веса по x
                    let wx0 = 1.0 - x_frac;
                    let wx1 = x_frac;
                    // веса по y
                    let wy0 = 1.0 - y_frac;
                    let wy1 = y_frac;
    
                    let i00 = (row0 + x0 as usize) * 4;
                    let i10 = (row0 + x1 as usize) * 4;
                    let i01 = (row1 + x0 as usize) * 4;
                    let i11 = (row1 + x1 as usize) * 4;
    
                    let w00 = wx0 * wy0;
                    let w10 = wx1 * wy0;
                    let w01 = wx0 * wy1;
                    let w11 = wx1 * wy1;
    
                    let r = (raw[i00] as f32 * w00
                           + raw[i10] as f32 * w10
                           + raw[i01] as f32 * w01
                           + raw[i11] as f32 * w11) as u8;
                    let g = (raw[i00 + 1] as f32 * w00
                           + raw[i10 + 1] as f32 * w10
                           + raw[i01 + 1] as f32 * w01
                           + raw[i11 + 1] as f32 * w11) as u8;
                    let b = (raw[i00 + 2] as f32 * w00
                           + raw[i10 + 2] as f32 * w10
                           + raw[i01 + 2] as f32 * w01
                           + raw[i11 + 2] as f32 * w11) as u8;
    
                    last_color = ((r as u32) << 16) | ((g as u32) << 8) | (b as u32);
                    last_src_x = x0;
                    last_color
                };
                self.backbuffer[idx] = color;
                idx += 1;
            }
        }
    }

    fn shift_backbuffer(&mut self, dx: i32, dy: i32, win_w: u32, win_h: u32) {
        let w = win_w as usize;
        let h = win_h as usize;
        
        // backbuffer ещё не соответствует размеру окна — полная перерисовка
        if self.backbuffer.len() != w * h { return; }

        // 1. Сдвиг содержимого (перекрывающиеся области — через copy_within)
        if dy != 0 {
            let shift_rows = dy.unsigned_abs() as usize * w;
            if dy > 0 {
                // вниз: копируем сверху вниз, чтобы не затереть
                let d = dy as usize;
                for y in ((d)..h).rev() {
                    let src = (y - d) * w;
                    let dst = y * w;
                    self.backbuffer.copy_within(src..src + w, dst);
                }
            } else {
                let d = (-dy) as usize;
                for y in 0..(h - d) {
                    let src = (y + d) * w;
                    let dst = y * w;
                    self.backbuffer.copy_within(src..src + w, dst);
                }
            }
            let _ = shift_rows;
        }

        if dx != 0 {
            let d = dx.unsigned_abs() as usize;
            for y in 0..h {
                let row = y * w;
                if dx > 0 {
                    // вправо
                    self.backbuffer.copy_within(row..row + w - d, row + d);
                } else {
                    // влево
                    self.backbuffer.copy_within(row + d..row + w, row);
                }
            }
        }

        // 2. Дозаполнить освободившиеся полосы обратной выборкой
        //    (только края, а не весь экран)
        self.fill_strips(dx, dy, win_w, win_h);
    }

    fn fill_strips(&mut self, dx: i32, dy: i32, win_w: u32, win_h: u32) {
        let w = win_w as usize;
        let h = win_h as usize;
        let inv_zoom = 1.0 / self.zoom;
        let (img_w, img_h) = self.img.dimensions();
        let img_w_f = img_w as f32;
        let img_h_f = img_h as f32;
        let raw = self.img.as_raw();
        let img_w_usize = img_w as usize;
    
        // Вспомогательная функция: вычислить цвет пикселя (x, y) окна
        // с той же билинейной интерполяцией, что и в full_redraw.
        let mut fill_pixel = |buf: &mut Vec<u32>, x: usize, y: usize| {
            let fy = (y as f32 - self.offset_y) * inv_zoom;
            let row_oob = fy < 0.0 || fy >= (img_h - 1) as f32;
    
            let color = if row_oob {
                self.background_color
            } else {
                let fx = (x as f32 - self.offset_x) * inv_zoom;
                if fx < 0.0 || fx >= (img_w - 1) as f32 {
                    self.background_color
                } else {
                    let y0 = (fy.floor() as u32).min(img_h - 1);
                    let y1 = (y0 + 1).min(img_h - 1);
                    let y_frac = fy - y0 as f32;
    
                    let x0 = (fx.floor() as u32).min(img_w - 1);
                    let x1 = (x0 + 1).min(img_w - 1);
                    let x_frac = fx - x0 as f32;
    
                    let row0 = y0 as usize * img_w_usize;
                    let row1 = y1 as usize * img_w_usize;
    
                    let i00 = (row0 + x0 as usize) * 4;
                    let i10 = (row0 + x1 as usize) * 4;
                    let i01 = (row1 + x0 as usize) * 4;
                    let i11 = (row1 + x1 as usize) * 4;
    
                    let wx0 = 1.0 - x_frac;
                    let wx1 = x_frac;
                    let wy0 = 1.0 - y_frac;
                    let wy1 = y_frac;
    
                    let w00 = wx0 * wy0;
                    let w10 = wx1 * wy0;
                    let w01 = wx0 * wy1;
                    let w11 = wx1 * wy1;
    
                    let r = (raw[i00] as f32 * w00
                           + raw[i10] as f32 * w10
                           + raw[i01] as f32 * w01
                           + raw[i11] as f32 * w11) as u8;
                    let g = (raw[i00 + 1] as f32 * w00
                           + raw[i10 + 1] as f32 * w10
                           + raw[i01 + 1] as f32 * w01
                           + raw[i11 + 1] as f32 * w11) as u8;
                    let b = (raw[i00 + 2] as f32 * w00
                           + raw[i10 + 2] as f32 * w10
                           + raw[i01 + 2] as f32 * w01
                           + raw[i11 + 2] as f32 * w11) as u8;
    
                    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
                }
            };
    
            buf[y * w + x] = color;
        };
    
        // 1. Горизонтальная полоса (верх или низ) на всю ширину
        if dy != 0 {
            let (y0, y1) = if dy > 0 {
                (0, dy as usize)
            } else {
                (h - (-dy) as usize, h)
            };
            for y in y0..y1 {
                for x in 0..w {
                    fill_pixel(&mut self.backbuffer, x, y);
                }
            }
        }
        
        // 2. Вертикальная полоса (лево или право) на оставшейся высоте
        if dx != 0 {
            let (x0, x1) = if dx > 0 {
                (0, dx as usize)
            } else {
                (w - (-dx) as usize, w)
            };
            let (y_start, y_end) = if dy > 0 {
                (dy as usize, h)
            } else if dy < 0 {
                (0, h - (-dy) as usize)
            } else {
                (0, h)
            };
        
            for y in y_start..y_end {
                for x in x0..x1 {
                    fill_pixel(&mut self.backbuffer, x, y);
                }
            }
        }
    }

    fn rotate_img(&mut self){
        self.img = imageops::rotate90(&self.img);
        self.needs_fit = true;
        self.needs_full_redraw = true;
    }

    fn flip_img_h(&mut self){
        self.img = imageops::flip_horizontal(&self.img);
        self.needs_fit = true;
        self.needs_full_redraw = true;
    }
    
    fn flip_img_v(&mut self){
        self.img = imageops::flip_vertical(&self.img);
        self.needs_fit = true;
        self.needs_full_redraw = true;
    }

    fn open_next_img(&mut self){
        for i in 0..self.img_list.len(){
            if self.img_list[i] == self.title{
                if i >= (self.img_list.len() - 1){
                    self.title = self.img_list[0].clone();
                } else {
                    self.title = self.img_list[i+1].clone();
                }
                break
            }
        }
        self.img = image::open(self.title.clone())
            .expect("Не удалось открыть изображение")
            .to_rgba8(); // пробуем открыть изображение
        self.needs_fit = true;
        self.needs_full_redraw = true;
    }

    fn open_prev_img(&mut self){
        for i in 0..self.img_list.len(){
            if self.img_list[i] == self.title{
                if i == 0{
                    self.title = self.img_list[self.img_list.len() - 1].clone();
                } else {
                    self.title = self.img_list[i - 1].clone();
                }
                break
            }
        }
        self.img = image::open(self.title.clone())
            .expect("Не удалось открыть изображение")
            .to_rgba8(); // пробуем открыть изображение
        self.needs_fit = true;
        self.needs_full_redraw = true;
    }
}


impl ApplicationHandler for App{
    fn resumed(&mut self, event_loop: &ActiveEventLoop){
        let attributes = Window::default_attributes()
                            //.with_title(self.title.clone())
                            .with_inner_size(LogicalSize::new(800, 600));

        let window = Arc::new(event_loop.create_window(attributes).unwrap());
        let context = Context::new(window.clone()).unwrap();
        let surface = Surface::new(&context, window.clone()).unwrap();

        self.window = Some(window);
        self.surface = Some(surface);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop,
                                id: WindowId, event: WindowEvent){
        match event{
            WindowEvent::CloseRequested => {
                //println!("Выход из программы");
                event_loop.exit();
            },
            WindowEvent::RedrawRequested => {
                // проверяем наличие окна и поверхности
                let Some(window) = self.window.clone() else { return };
                let size = window.inner_size(); // размер окна
                if size.width == 0 || size.height == 0 { return; } // проверяем, что размер окна не равен 0

                let (w, h) = (size.width, size.height);
                if w == 0 || h == 0 { return; }
                
                if self.needs_fit == true{
                    let a = self.title.clone();
                    window.set_title(&format!("My app {a}"));
                    let (img_w, img_h) = self.img.dimensions(); // параметры изображения
                    self.set_fullscreen(img_w, img_h, size.width, size.height);
                    //println!("первый запуск");
                }
                
                if self.needs_full_redraw || self.backbuffer_size != (w, h) || self.backbuffer.len() != (w * h) as usize {
                    // размер изменился или первый кадр — полная перерисовка
                    self.full_redraw(w, h);
                    self.backbuffer_size = (w, h);
                    self.needs_full_redraw = false;
                }

                let surface = self.surface.as_mut().unwrap();
                surface.resize(
                    NonZeroU32::new(w).unwrap(),
                    NonZeroU32::new(h).unwrap()
                ).unwrap();
                
                let mut buffer = surface.buffer_mut().unwrap(); 
                buffer.copy_from_slice(&self.backbuffer);
                buffer.present().unwrap();
            },
            WindowEvent::MouseInput { state: ElementState::Pressed,
                                        button: MouseButton::Left, .. } => {
                self.is_dragging = true;
            },
            WindowEvent::MouseInput { state: ElementState::Released,
                                        button: MouseButton::Left, .. } => {
                self.is_dragging = false;
            },
            WindowEvent::CursorMoved{position, ..} => {
                if self.is_dragging {
                    let dx = position.x as f32 - self.last_cursor.0;
                    let dy = position.y as f32 - self.last_cursor.1;
                    self.last_cursor = (position.x as f32, position.y as f32);

                    let old_offset_x = self.offset_x;
                    let old_offset_y = self.offset_y;
                    self.offset_x += dx;
                    self.offset_y += dy;
                    let (win_w, win_h) = if let Some(w) = &self.window {
                        let s = w.inner_size(); (s.width, s.height)
                    } else { (0, 0) };
                    self.clamp_offset(win_w, win_h);

                    let actual_dx = self.offset_x - old_offset_x;
                    let actual_dy = self.offset_y - old_offset_y;
                    self.drag_accum_x += actual_dx;
                    self.drag_accum_y += actual_dy;
                    
                    let dx_i = self.drag_accum_x.trunc() as i32;
                    let dy_i = self.drag_accum_y.trunc() as i32;
                    
                    self.drag_accum_x -= dx_i as f32;
                    self.drag_accum_y -= dy_i as f32;

                    //eprintln!("dx={:.2} dy={:.2} actual_dx={:.2} actual_dy={:.2} dx_i={} dy_i={}", dx, dy, actual_dx, actual_dy, dx_i, dy_i);

                    if dx_i != 0 || dy_i != 0 {
                        //eprintln!("dy_i: {} dx_i: {}", dy_i, dx_i);
                        self.shift_backbuffer(dx_i, dy_i, win_w, win_h);
                        if let Some(w) = &self.window { w.request_redraw(); }
                    }
                } else {
                    self.last_cursor = (position.x as f32, position.y as f32);
                }
            }, 
            WindowEvent::MouseWheel{delta, ..} => {
                let scroll = match delta{
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(pos) => pos.y as f32 / 50.0,
                };
                self.zoom_img('s', scroll);
            },
            WindowEvent::KeyboardInput{
                    event: KeyEvent{
                        physical_key,
                        state: ElementState::Pressed,
                        ..
                    },
                    ..
            } => {
                match physical_key{
                    PhysicalKey::Code(KeyCode::ArrowUp) => {
                        self.zoom_img('a', 1.0);
                    },
                    PhysicalKey::Code(KeyCode::ArrowDown) => {
                        self.zoom_img('a', -1.0);
                    },
                    PhysicalKey::Code(KeyCode::ArrowRight) => {
                        self.open_next_img();
                        if let Some(w) = &self.window { w.request_redraw(); }
                    },
                    PhysicalKey::Code(KeyCode::ArrowLeft) => {
                        self.open_prev_img();
                        if let Some(w) = &self.window { w.request_redraw(); }
                    },
                    PhysicalKey::Code(KeyCode::KeyR) => {
                        self.rotate_img();
                        if let Some(w) = &self.window { w.request_redraw(); }
                    },
                    PhysicalKey::Code(KeyCode::KeyV) => {
                        self.flip_img_v();
                        if let Some(w) = &self.window { w.request_redraw(); }
                    },
                    PhysicalKey::Code(KeyCode::KeyH) => {
                        self.flip_img_h();
                        if let Some(w) = &self.window { w.request_redraw(); }
                    },
                    _ => {}
                }
            }
            _ => ()
        }
    }
}

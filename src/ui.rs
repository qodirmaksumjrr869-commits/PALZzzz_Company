use macroquad::prelude::*;

pub fn text_center(text: &str, y: f32, size: f32, color: Color) {
    let d = measure_text(text, None, size as u16, 1.0);
    draw_text(text, screen_width()/2.0-d.width/2.0, y, size, color);
}
pub fn panel(x:f32,y:f32,w:f32,h:f32) {
    draw_rectangle(x,y,w,h,Color::new(0.025,0.045,0.08,0.94));
    draw_rectangle_lines(x,y,w,h,2.0,Color::new(0.18,0.75,0.82,1.0));
}
pub fn button(label:&str,x:f32,y:f32,w:f32,h:f32)->bool {
    let (mx,my)=mouse_position();
    let hovered=mx>=x && mx<=x+w && my>=y && my<=y+h;
    let c=if hovered {Color::new(0.10,0.42,0.48,1.0)} else {Color::new(0.06,0.20,0.27,1.0)};
    draw_rectangle(x,y,w,h,c);
    draw_rectangle_lines(x,y,w,h,1.5,SKYBLUE);
    let s=22.0; let d=measure_text(label,None,s as u16,1.0);
    draw_text(label,x+w/2.0-d.width/2.0,y+h/2.0+7.0,s,WHITE);
    hovered && is_mouse_button_pressed(MouseButton::Left)
}

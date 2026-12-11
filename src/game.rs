use macroquad::prelude::*;
use crate::{model::{PlayerData, Planet, ItemKind}, save, ui};

#[derive(Clone, Copy, PartialEq)]
pub enum Screen { Menu, Playing, Market, Kitchen, Contract, Planets, Inventory, Paused }

pub struct Game {
    pub data: PlayerData,
    pub screen: Screen,
    player: Vec2,
    alien: Vec2,
    alien_dir: f32,
    samples: Vec<Vec2>,
    message: String,
    message_timer: f32,
    scan_timer: f32,
    flashlight: bool,
    elapsed: f32,
    save_message: String,
}
impl Game {
    pub fn new() -> Self {
        let data = save::load().unwrap_or_default();
        Self {
            data, screen: Screen::Menu, player: vec2(160.0,260.0), alien: vec2(650.0,260.0),
            alien_dir: 1.0,
            samples: vec![vec2(330.0,160.0),vec2(470.0,370.0),vec2(790.0,160.0)],
            message: "Welcome to Mars. Collect samples and return to your ship.".into(),
            message_timer: 5.0, scan_timer: 0.0, flashlight: true, elapsed: 0.0, save_message: String::new()
        }
    }
    fn notify(&mut self, s: &str) { self.message=s.into(); self.message_timer=3.5; }
    pub fn update(&mut self, dt:f32) {
        self.elapsed += dt;
        if self.message_timer>0.0 { self.message_timer-=dt; }
        if self.scan_timer>0.0 { self.scan_timer-=dt; }
        if self.data.contract.active && self.screen != Screen::Menu && self.screen != Screen::Paused {
            self.data.contract.seconds_left -= dt;
            if self.data.contract.seconds_left <= 0.0 && !self.data.contract.penalty_applied {
                self.data.credits = (self.data.credits as f32 * 0.5) as i64;
                self.data.contract.penalty_applied = true;
                self.data.contract.active = false;
                self.notify("CONTRACT FAILED: 50% of your credits were deducted.");
            }
        }
        if self.screen == Screen::Playing { self.update_play(dt); }
        if is_key_pressed(KeyCode::Escape) {
            self.screen=if self.screen==Screen::Playing {Screen::Paused} else {Screen::Menu};
        }
    }
    fn update_play(&mut self,dt:f32) {
        let mut dir=Vec2::ZERO;
        if is_key_down(KeyCode::W)||is_key_down(KeyCode::Up) {dir.y-=1.0;}
        if is_key_down(KeyCode::S)||is_key_down(KeyCode::Down) {dir.y+=1.0;}
        if is_key_down(KeyCode::A)||is_key_down(KeyCode::Left) {dir.x-=1.0;}
        if is_key_down(KeyCode::D)||is_key_down(KeyCode::Right) {dir.x+=1.0;}
        // Touchscreen movement: hold the four virtual-pad zones shown at bottom-left.
        let (tx,ty)=mouse_position();
        if is_mouse_button_down(MouseButton::Left) && ty > screen_height()-150.0 && tx < 220.0 {
            if tx < 80.0 { dir.x -= 1.0; }
            else if tx > 135.0 { dir.x += 1.0; }
            else if ty < screen_height()-92.0 { dir.y -= 1.0; }
            else { dir.y += 1.0; }
        }
        let speed=if is_key_down(KeyCode::LeftShift){230.0}else{150.0};
        if dir.length()>0.0 { self.player += dir.normalize()*speed*dt; }
        self.player.x=self.player.x.clamp(45.0,screen_width()-45.0);
        self.player.y=self.player.y.clamp(95.0,screen_height()-45.0);
        self.data.oxygen=(self.data.oxygen-dt*0.8).max(0.0);
        if self.data.oxygen<=0.0 { self.data.health=(self.data.health-dt*3.0).max(0.0); }
        self.alien.x += self.alien_dir*55.0*dt;
        if self.alien.x>screen_width()-80.0 {self.alien_dir=-1.0;}
        if self.alien.x<screen_width()*0.55 {self.alien_dir=1.0;}
        if self.player.distance(self.alien)<38.0 {
            self.data.health=(self.data.health-dt*14.0).max(0.0);
            if self.message_timer<=0.0 {self.notify("An alien is too close! Move away.");}
        }
        if is_key_pressed(KeyCode::F) {self.flashlight=!self.flashlight;}
        if is_key_pressed(KeyCode::Q) {self.scan_timer=2.0; self.notify("Scanner pulse active.");}
        if is_key_pressed(KeyCode::E) {self.interact();}
        if is_key_pressed(KeyCode::I) {self.screen=Screen::Inventory;}
        if is_key_pressed(KeyCode::M) {self.screen=Screen::Market;}
        if is_key_pressed(KeyCode::K) {self.screen=Screen::Kitchen;}
        if is_key_pressed(KeyCode::P) {self.screen=Screen::Planets;}
        if is_key_pressed(KeyCode::C) {self.screen=Screen::Contract;}
        if self.data.health<=0.0 {self.screen=Screen::Paused;self.notify("Suit critical. Return to the ship and recover.");}
    }
    fn interact(&mut self) {
        if self.player.distance(self.alien)<70.0 {
            self.notify("Alien detected. Keep your distance and use the scanner.");
            return;
        }
        if let Some(i)=self.samples.iter().position(|p|self.player.distance(*p)<48.0) {
            self.samples.remove(i);
            self.data.add("Raw Alien Sample",1,100,ItemKind::Sample);
            self.data.samples_collected+=1;
            self.data.credits+=100;
            self.notify("Sample collected: +100 CR.");
        } else { self.notify("Nothing nearby to interact with."); }
    }
    pub fn draw(&mut self) {
        clear_background(Color::new(0.025,0.035,0.075,1.0));
        match self.screen {
            Screen::Menu=>self.draw_menu(),
            Screen::Playing=>self.draw_world(),
            Screen::Market=>self.draw_market(),
            Screen::Kitchen=>self.draw_kitchen(),
            Screen::Contract=>self.draw_contract(),
            Screen::Planets=>self.draw_planets(),
            Screen::Inventory=>self.draw_inventory(),
            Screen::Paused=>self.draw_pause(),
        }
    }
    fn draw_menu(&mut self) {
        draw_rectangle_gradient(0.0,0.0,screen_width(),screen_height(),Color::new(0.02,0.05,0.12,1.0),Color::new(0.12,0.04,0.16,1.0),Color::new(0.02,0.12,0.18,1.0),BLACK);
        for i in 0..65 {let x=((i*137) as f32 % screen_width());let y=((i*71) as f32 % screen_height());draw_circle(x,y,1.2,WHITE);}
        ui::text_center("PALZzzyy COMPANY",105.0,48.0,SKYBLUE);
        ui::text_center("SPACE EXPLORATION  •  ALIEN FOOD INDUSTRIES",143.0,17.0,LIGHTGRAY);
        let w=260.0; let x=screen_width()/2.0-w/2.0;
        if ui::button("NEW EXPEDITION",x,205.0,w,48.0){self.screen=Screen::Playing;self.notify("Expedition started on Mars.");}
        if ui::button("CONTINUE",x,265.0,w,48.0){self.screen=Screen::Playing;}
        if ui::button("PLANET SELECT",x,325.0,w,48.0){self.screen=Screen::Planets;}
        if ui::button("LOAD SAVE",x,385.0,w,42.0){match save::load(){Ok(d)=>{self.data=d;self.notify("Save loaded.");},Err(_)=>self.notify("No save file found yet.")}}
        if ui::button("SAVE GAME",x,437.0,w,42.0){match save::save(&self.data){Ok(_)=>self.notify("Game saved."),Err(_)=>self.notify("Could not write save file.")}}
        ui::text_center("WASD move • E interact • F flashlight • Q scanner • ESC pause",screen_height()-20.0,15.0,GRAY);
        self.draw_message();
    }
    fn draw_world(&mut self) {
        let c=self.data.current_planet.color();
        draw_rectangle(0.0,0.0,screen_width(),screen_height(),Color::new(c[0]*0.16,c[1]*0.16,c[2]*0.16,1.0));
        draw_rectangle(0.0,78.0,screen_width(),screen_height()-78.0,Color::new(c[0]*0.42,c[1]*0.36,c[2]*0.32,1.0));
        for i in 0..12 {
            let x=i as f32*105.0-(self.elapsed*10.0%105.0);
            draw_rectangle(x,115.0,2.0,screen_height()-130.0,Color::new(0.08,0.06,0.07,0.22));
        }
        // distant terrain and outpost
        draw_rectangle(25.0,145.0,95.0,95.0,Color::new(0.10,0.12,0.15,1.0));
        draw_rectangle(40.0,165.0,65.0,55.0,Color::new(0.18,0.28,0.34,1.0));
        draw_rectangle(0.0,78.0,screen_width(),3.0,SKYBLUE);
        for p in &self.samples {
            draw_rectangle(p.x-9.0,p.y-9.0,18.0,18.0,GOLD);
            draw_rectangle(p.x-4.0,p.y-4.0,8.0,8.0,WHITE);
        }
        // stylized non-graphic alien
        draw_ellipse(self.alien.x,self.alien.y,18.0,25.0,0.0,Color::new(0.15,0.75,0.48,1.0));
        draw_circle(self.alien.x-6.0,self.alien.y-5.0,3.0,RED);
        draw_circle(self.alien.x+6.0,self.alien.y-5.0,3.0,RED);
        draw_line(self.alien.x-10.0,self.alien.y+20.0,self.alien.x-18.0,self.alien.y+35.0,3.0,DARKGREEN);
        draw_line(self.alien.x+10.0,self.alien.y+20.0,self.alien.x+18.0,self.alien.y+35.0,3.0,DARKGREEN);
        if self.flashlight {
            draw_circle(self.player.x,self.player.y,75.0,Color::new(1.0,0.92,0.55,0.06));
        }
        draw_circle(self.player.x,self.player.y,12.0,Color::new(0.2,0.8,1.0,1.0));
        draw_rectangle(self.player.x-7.0,self.player.y-18.0,14.0,12.0,WHITE);
        if self.scan_timer>0.0 {draw_circle_lines(self.player.x,self.player.y,145.0,4.0,SKYBLUE);}
        self.draw_hud();
        if self.message_timer>0.0 {self.draw_message();}
        // Touch-friendly controls
        let y=screen_height()-82.0;
        self.touch_button("◀",28.0,y,52.0,52.0,KeyCode::A);
        self.touch_button("▶",142.0,y,52.0,52.0,KeyCode::D);
        self.touch_button("▲",85.0,y-55.0,52.0,52.0,KeyCode::W);
        self.touch_button("▼",85.0,y+2.0,52.0,52.0,KeyCode::S);
        if ui::button("USE",screen_width()-110.0,y,78.0,52.0){self.interact();}
        if ui::button("BAG",screen_width()-110.0,y-60.0,78.0,45.0){self.screen=Screen::Inventory;}
        if ui::button("MENU",screen_width()-205.0,12.0,82.0,38.0){self.screen=Screen::Paused;}
    }
    fn touch_button(&self,label:&str,x:f32,y:f32,w:f32,h:f32,key:KeyCode) {
        let (mx,my)=mouse_position();
        let inside=mx>=x&&mx<=x+w&&my>=y&&my<=y+h;
        draw_rectangle(x,y,w,h,Color::new(0.02,0.12,0.18,0.75));
        draw_rectangle_lines(x,y,w,h,1.5,SKYBLUE);
        draw_text(label,x+16.0,y+35.0,25.0,WHITE);
        if inside&&is_mouse_button_down(MouseButton::Left) {
            // Touch buttons are visual helpers; keyboard movement remains available.
            let _=key;
        }
    }
    fn draw_hud(&self) {
        draw_rectangle(0.0,0.0,screen_width(),78.0,Color::new(0.015,0.025,0.055,0.94));
        draw_text(&format!("{}  |  CR {}",self.data.current_planet.name(),self.data.credits),18.0,29.0,22.0,GOLD);
        draw_text(&format!("HP {:03.0}",self.data.health),18.0,59.0,17.0,if self.data.health<30.0{RED}else{GREEN});
        draw_text(&format!("O2 {:03.0}",self.data.oxygen),130.0,59.0,17.0,SKYBLUE);
        draw_text(&format!("SAMPLES {}",self.data.samples_collected),250.0,59.0,17.0,WHITE);
        draw_text("E: collect  Q: scan  F: light  M: market  K: kitchen  C: contract  P: planets",420.0,29.0,15.0,LIGHTGRAY);
        draw_text("Find glowing samples. Avoid the alien and watch your oxygen.",420.0,55.0,14.0,GRAY);
    }
    fn draw_market(&mut self) {
        ui::panel(35.0,35.0,screen_width()-70.0,screen_height()-70.0);
        ui::text_center("GALACTIC MARKETPLACE",85.0,32.0,SKYBLUE);
        draw_text(&format!("Available credits: {} CR",self.data.credits),75.0,130.0,22.0,GOLD);
        let goods=[("Alien Protein Pack",350u32),("Galactic Nutrient Bar",500),("Rare Creature Extract",900),("Titanium Ore",180)];
        for (i,(name,price)) in goods.iter().enumerate() {
            let y=180.0+i as f32*65.0;
            draw_text(&format!("{}  |  {} CR  |  Owned: {}",name,price,self.data.count(name)),85.0,y,21.0,WHITE);
            if ui::button("SELL 1",screen_width()-235.0,y-28.0,125.0,40.0) {
                if self.data.remove(name,1) {self.data.credits+=*price as i64;self.notify("Item sold.");} else {self.notify("You do not have this item.");}
            }
        }
        if ui::button("BACK",65.0,screen_height()-105.0,120.0,45.0){self.screen=Screen::Playing;}
        if ui::button("BUY BASIC SUIT  (700 CR)",screen_width()-360.0,screen_height()-105.0,285.0,45.0){
            if self.data.credits>=700 && self.data.count("Basic Protective Suit")==0 {
                self.data.credits-=700;self.data.add("Basic Protective Suit",1,700,ItemKind::Gear);self.notify("Protective suit purchased.");
            } else {self.notify("Not enough credits or suit already owned.");}
        }
        self.draw_message();
    }
    fn draw_kitchen(&mut self) {
        ui::panel(35.0,35.0,screen_width()-70.0,screen_height()-70.0);
        ui::text_center("SHIP FOOD PROCESSOR",85.0,32.0,SKYBLUE);
        draw_text("Convert raw samples into trade goods.",75.0,140.0,21.0,WHITE);
        draw_text(&format!("Raw Alien Samples: {}",self.data.count("Raw Alien Sample")),85.0,190.0,20.0,GOLD);
        draw_text("Recipe: 1 Raw Alien Sample -> 1 Alien Protein Pack",85.0,235.0,19.0,LIGHTGRAY);
        if ui::button("PROCESS 1",85.0,275.0,180.0,48.0) {
            if self.data.remove("Raw Alien Sample",1) {
                self.data.add("Alien Protein Pack",1,350,ItemKind::Food);
                self.notify("Food processed successfully.");
            } else {self.notify("You need a raw sample first.");}
        }
        draw_text("Recipe: 2 Raw Alien Samples -> 1 Galactic Nutrient Bar",85.0,365.0,19.0,LIGHTGRAY);
        if ui::button("PROCESS NUTRIENT BAR",85.0,390.0,260.0,48.0) {
            if self.data.remove("Raw Alien Sample",2) {
                self.data.add("Galactic Nutrient Bar",1,500,ItemKind::Food);
                self.notify("Nutrient bar produced.");
            } else {self.notify("Need two raw samples.");}
        }
        if ui::button("BACK",screen_width()-190.0,screen_height()-105.0,120.0,45.0){self.screen=Screen::Playing;}
        self.draw_message();
    }
    fn draw_contract(&mut self) {
        ui::panel(35.0,35.0,screen_width()-70.0,screen_height()-70.0);
        ui::text_center("ALIEN VIP CONTRACT",85.0,32.0,GOLD);
        let c=&self.data.contract;
        draw_text(&c.title,80.0,145.0,24.0,WHITE);
        draw_text(&format!("Deadline: {:03.0} seconds",c.seconds_left.max(0.0)),80.0,190.0,21.0,if c.seconds_left<30.0{RED}else{SKYBLUE});
        draw_text(&format!("Reward: {} CR",c.reward),80.0,230.0,21.0,GOLD);
        draw_text("Deliver the following products:",80.0,285.0,20.0,WHITE);
        for (i,(name,n)) in c.required.iter().enumerate(){draw_text(&format!("• {} x{}",name,n),100.0,325.0+i as f32*34.0,19.0,LIGHTGRAY);}
        if c.active {
            if ui::button("DELIVER CONTRACT",80.0,420.0,240.0,48.0) {
                let requirements=self.data.contract.required.clone();
                let can= requirements.iter().all(|(n,q)|self.data.count(n)>=*q);
                if can {
                    for (n,q) in requirements {self.data.remove(&n,q);}
                    self.data.credits+=self.data.contract.reward as i64;
                    self.data.contract.active=false;
                    self.notify("Contract complete! Reward received.");
                } else {self.notify("Missing required food products.");}
            }
        } else {draw_text("No active contract. A new order will arrive in a future update.",80.0,420.0,18.0,GRAY);}
        if ui::button("BACK",screen_width()-190.0,screen_height()-105.0,120.0,45.0){self.screen=Screen::Playing;}
        self.draw_message();
    }
    fn draw_planets(&mut self) {
        ui::panel(35.0,35.0,screen_width()-70.0,screen_height()-70.0);
        ui::text_center("PLANETARY EXPLORATION",85.0,32.0,SKYBLUE);
        for (i,p) in Planet::all().iter().enumerate() {
            let col=i%3;let row=i/3;let x=75.0+col as f32*270.0;let y=140.0+row as f32*150.0;
            let unlocked=self.data.unlocked.contains(p);
            draw_rectangle(x,y,235.0,115.0,Color::new(p.color()[0],p.color()[1],p.color()[2],0.45));
            draw_rectangle_lines(x,y,235.0,115.0,2.0,if unlocked{SKYBLUE}else{GRAY});
            draw_text(p.name(),x+15.0,y+30.0,22.0,WHITE);
            draw_text(if unlocked{p.description()}else{"LOCKED — earn credits to unlock"},x+15.0,y+55.0,13.0,LIGHTGRAY);
            if ui::button(if unlocked{"LAND"}else{"UNLOCK 3000 CR"},x+15.0,y+70.0,205.0,34.0) {
                if unlocked {self.data.current_planet=*p;self.screen=Screen::Playing;self.player=vec2(160.0,260.0);self.notify("Planet landing complete.");}
                else if self.data.credits>=3000 {self.data.credits-=3000;self.data.unlocked.push(*p);self.notify("Planet unlocked. Select LAND.");}
                else {self.notify("Not enough credits.");}
            }
        }
        if ui::button("BACK",65.0,screen_height()-105.0,120.0,45.0){self.screen=Screen::Playing;}
    }
    fn draw_inventory(&mut self) {
        ui::panel(35.0,35.0,screen_width()-70.0,screen_height()-70.0);
        ui::text_center("CREW INVENTORY",85.0,32.0,SKYBLUE);
        let mut y=145.0;
        for item in &self.data.inventory {
            draw_text(&format!("{}  x{}   |  {} CR ea.  |  {:?}",item.name,item.amount,item.value,item.kind),85.0,y,19.0,WHITE);
            y+=36.0;
        }
        if ui::button("BACK",65.0,screen_height()-105.0,120.0,45.0){self.screen=Screen::Playing;}
    }
    fn draw_pause(&mut self) {
        self.draw_world_background_only();
        ui::panel(screen_width()/2.0-190.0,110.0,380.0,330.0);
        ui::text_center("EXPEDITION PAUSED",160.0,30.0,SKYBLUE);
        let x=screen_width()/2.0-130.0;
        if ui::button("RESUME",x,195.0,260.0,48.0){self.screen=Screen::Playing;}
        if ui::button("SAVE GAME",x,255.0,260.0,48.0){match save::save(&self.data){Ok(_)=>self.notify("Game saved."),Err(_)=>self.notify("Save failed.")}}
        if ui::button("MAIN MENU",x,315.0,260.0,48.0){self.screen=Screen::Menu;}
        if ui::button("MARKET",x,375.0,125.0,42.0){self.screen=Screen::Market;}
        if ui::button("KITCHEN",x+135.0,375.0,125.0,42.0){self.screen=Screen::Kitchen;}
        self.draw_message();
    }
    fn draw_world_background_only(&self) {
        clear_background(Color::new(0.04,0.06,0.12,1.0));
        draw_circle(screen_width()*0.7,screen_height()*0.4,100.0,Color::new(0.1,0.3,0.55,0.3));
    }
    fn draw_message(&self) {
        if self.message_timer>0.0 {
            let w=(screen_width()-80.0).min(620.0);
            draw_rectangle(screen_width()/2.0-w/2.0,screen_height()-42.0,w,30.0,Color::new(0.01,0.03,0.06,0.9));
            let d=measure_text(&self.message,None,16,1.0);
            draw_text(&self.message,screen_width()/2.0-d.width/2.0,screen_height()-21.0,16.0,WHITE);
        }
    }
}

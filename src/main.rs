#![windows_subsystem = "windows"]

use macroquad::prelude::*;
use std::collections::VecDeque;

const ROWS: usize = 10;
const COLS: usize = 14;
const CELL: f32 = 58.0;
const NUM_PKM: usize = 12;
const MAX_LEVEL: usize = 5;

const IMGS: [&[u8]; NUM_PKM] = [
    include_bytes!("../assets/1.png"), include_bytes!("../assets/2.png"),
    include_bytes!("../assets/3.png"), include_bytes!("../assets/4.png"),
    include_bytes!("../assets/5.png"), include_bytes!("../assets/6.png"),
    include_bytes!("../assets/7.png"), include_bytes!("../assets/8.png"),
    include_bytes!("../assets/9.png"), include_bytes!("../assets/10.png"),
    include_bytes!("../assets/11.png"), include_bytes!("../assets/12.png"),
];

const FONT_DATA: &[u8] = include_bytes!("C:\\Windows\\Fonts\\segoeui.ttf");

#[derive(PartialEq)]
enum State { Playing, LevelClear, Victory, GameOver }

#[macroquad::main("Pikachu Remake")]
async fn main() {
    let f = load_ttf_font_from_bytes(FONT_DATA).ok();
    let mut texs = Vec::new();
    for b in IMGS {
        let t = Texture2D::from_file_with_format(b, Some(ImageFormat::Png));
        t.set_filter(FilterMode::Linear);
        texs.push(t);
    }

    let mut level = 1;
    let mut board = new_board();
    let mut sel: Option<(usize, usize)> = None;
    let mut line_fx: Option<(Vec<(usize, usize)>, f64)> = None;
    let mut score = 0;
    let mut max_time = 180.0;
    let mut time_left = max_time;
    let mut state = State::Playing;

    loop {
        clear_background(Color::from_rgba(18, 22, 33, 255));
        let (ox, oy, sw, sh) = (12.0, 72.0, screen_width(), screen_height());

        if state == State::Playing {
            time_left -= get_frame_time();
            if time_left <= 0.0 { time_left = 0.0; state = State::GameOver; }
        }

        // Thanh tiêu đề hiển thị Level, Điểm, Thời gian
        draw_rectangle(0.0, 0.0, sw, 62.0, Color::from_rgba(28, 34, 48, 255));
        draw_text_ex(&format!("MÀN {}/{}", level, MAX_LEVEL), 20.0, 38.0, TextParams { font: f.as_ref(), font_size: 24, color: SKYBLUE, ..Default::default() });
        draw_text_ex(&format!("ĐIỂM: {}", score), 145.0, 38.0, TextParams { font: f.as_ref(), font_size: 24, color: GOLD, ..Default::default() });

        let (bx, by, bw, bh) = (365.0, 18.0, 230.0, 24.0);
        let ratio = (time_left / max_time).clamp(0.0, 1.0);
        let col = if ratio > 0.5 { GREEN } else if ratio > 0.25 { ORANGE } else { RED };
        draw_rectangle(bx, by, bw, bh, Color::from_rgba(15, 18, 26, 255));
        draw_rectangle(bx, by, bw * ratio, bh, col);
        draw_rectangle_lines(bx, by, bw, bh, 2.0, LIGHTGRAY);
        draw_text_ex(&format!("{:.0}s", time_left.ceil()), bx + 95.0, by + 19.0, TextParams { font: f.as_ref(), font_size: 20, color: WHITE, ..Default::default() });

        let shuf = Rect::new(635.0, 15.0, 145.0, 30.0);
        let m = mouse_position();
        let h_shuf = shuf.contains(vec2(m.0, m.1));
        draw_rectangle(shuf.x, shuf.y, shuf.w, shuf.h, if h_shuf { Color::from_rgba(70, 85, 115, 255) } else { Color::from_rgba(48, 58, 80, 255) });
        draw_text_ex("Xáo trộn [R]", shuf.x + 22.0, shuf.y + 21.0, TextParams { font: f.as_ref(), font_size: 19, color: WHITE, ..Default::default() });

        if state == State::Playing {
            if is_key_pressed(KeyCode::R) || (is_mouse_button_pressed(MouseButton::Left) && h_shuf) {
                shuffle(&mut board);
                sel = None;
            }
            if is_mouse_button_pressed(MouseButton::Left) && !h_shuf && m.0 >= ox && m.1 >= oy {
                let (c, r) = (((m.0 - ox) / CELL) as usize, ((m.1 - oy) / CELL) as usize);
                if r > 0 && r < ROWS - 1 && c > 0 && c < COLS - 1 && board[r][c] != 0 {
                    if let Some((sr, sc)) = sel {
                        if (sr, sc) != (r, c) && board[sr][sc] == board[r][c] {
                            if let Some(p) = find_path(&board, (sr, sc), (r, c)) {
                                board[sr][sc] = 0;
                                board[r][c] = 0;
                                apply_gravity(&mut board, level);
                                score += 100;
                                line_fx = Some((p, get_time()));
                                if (1..ROWS - 1).all(|rr| (1..COLS - 1).all(|cc| board[rr][cc] == 0)) {
                                    score += (time_left as i32) * 10;
                                    state = if level < MAX_LEVEL { State::LevelClear } else { State::Victory };
                                }
                            }
                        }
                        sel = None;
                    } else { sel = Some((r, c)); }
                }
            }
        }

        for r in 1..ROWS - 1 {
            for c in 1..COLS - 1 {
                let v = board[r][c];
                if v == 0 { continue; }
                let (x, y, is_s) = (ox + c as f32 * CELL, oy + r as f32 * CELL, sel == Some((r, c)));
                draw_rectangle(x + 4.0, y + 6.0, CELL - 6.0, CELL - 6.0, Color::from_rgba(10, 12, 18, 200));
                draw_rectangle(x + 2.0, y + 2.0, CELL - 6.0, CELL - 6.0, if is_s { Color::from_rgba(255, 245, 180, 255) } else { Color::from_rgba(244, 247, 252, 255) });
                draw_texture_ex(&texs[(v - 1) as usize], x + 5.0, y + 5.0, WHITE, DrawTextureParams { dest_size: Some(vec2(CELL - 12.0, CELL - 12.0)), ..Default::default() });
                if is_s { draw_rectangle_lines(x + 1.0, y + 1.0, CELL - 4.0, CELL - 4.0, 3.5, ORANGE); }
                else { draw_rectangle_lines(x + 2.0, y + 2.0, CELL - 6.0, CELL - 6.0, 1.5, Color::from_rgba(180, 190, 210, 255)); }
            }
        }

        if let Some((ref p, t)) = line_fx {
            if get_time() - t < 0.25 {
                for i in 0..p.len() - 1 {
                    let (x1, y1) = (ox + p[i].1 as f32 * CELL + CELL / 2.0, oy + p[i].0 as f32 * CELL + CELL / 2.0);
                    let (x2, y2) = (ox + p[i + 1].1 as f32 * CELL + CELL / 2.0, oy + p[i + 1].0 as f32 * CELL + CELL / 2.0);
                    draw_line(x1, y1, x2, y2, 8.0, ORANGE);
                    draw_line(x1, y1, x2, y2, 3.5, YELLOW);
                }
            } else { line_fx = None; }
        }

        if state != State::Playing {
            draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(10, 14, 22, 210));
            let (px, py, pw, ph) = ((sw - 450.0) / 2.0, (sh - 260.0) / 2.0, 450.0, 260.0);
            draw_rectangle(px, py, pw, ph, Color::from_rgba(30, 38, 54, 255));
            draw_rectangle_lines(px, py, pw, ph, 3.0, if state == State::GameOver { RED } else { GOLD });

            let (title, tc, btn_txt) = match state {
                State::LevelClear => (format!("QUA MÀN {}!", level), SKYBLUE, "MÀN TIẾP THEO"),
                State::Victory => ("PHÁ ĐẢO TOÀN BỘ!".to_string(), GOLD, "CHƠI LẠI TỪ ĐẦU"),
                _ => ("HẾT GIỜ!".to_string(), RED, "CHƠI LẠI"),
            };
            draw_text_ex(&title, px + 85.0, py + 68.0, TextParams { font: f.as_ref(), font_size: 34, color: tc, ..Default::default() });
            draw_text_ex(&format!("Tổng điểm: {}", score), px + 130.0, py + 118.0, TextParams { font: f.as_ref(), font_size: 26, color: WHITE, ..Default::default() });

            let btn = Rect::new(px + 105.0, py + 160.0, 240.0, 52.0);
            let h_btn = btn.contains(vec2(m.0, m.1));
            draw_rectangle(btn.x, btn.y, btn.w, btn.h, if h_btn { Color::from_rgba(46, 204, 113, 255) } else { Color::from_rgba(39, 174, 96, 255) });
            draw_rectangle_lines(btn.x, btn.y, btn.w, btn.h, 2.0, WHITE);
            draw_text_ex(btn_txt, btn.x + 28.0, btn.y + 34.0, TextParams { font: f.as_ref(), font_size: 23, color: WHITE, ..Default::default() });

            if (is_mouse_button_pressed(MouseButton::Left) && h_btn) || is_key_pressed(KeyCode::Space) {
                if state == State::LevelClear { level += 1; } else { level = 1; score = 0; }
                max_time = (195.0 - (level as f32) * 15.0).max(90.0);
                time_left = max_time;
                board = new_board();
                sel = None;
                line_fx = None;
                state = State::Playing;
            }
        }
        next_frame().await;
    }
}

fn apply_gravity(b: &mut [[u8; COLS]; ROWS], lv: usize) {
    match lv {
        2 => { // Dồn xuống dưới
            for c in 1..COLS - 1 {
                let mut col: Vec<u8> = (1..ROWS - 1).filter_map(|r| if b[r][c] != 0 { Some(b[r][c]) } else { None }).collect();
                for r in (1..ROWS - 1).rev() { b[r][c] = col.pop().unwrap_or(0); }
            }
        }
        3 => { // Dồn lên trên
            for c in 1..COLS - 1 {
                let col: Vec<u8> = (1..ROWS - 1).filter_map(|r| if b[r][c] != 0 { Some(b[r][c]) } else { None }).collect();
                for (i, r) in (1..ROWS - 1).enumerate() { b[r][c] = *col.get(i).unwrap_or(&0); }
            }
        }
        4 => { // Dồn sang trái
            for r in 1..ROWS - 1 {
                let row: Vec<u8> = (1..COLS - 1).filter_map(|c| if b[r][c] != 0 { Some(b[r][c]) } else { None }).collect();
                for (i, c) in (1..COLS - 1).enumerate() { b[r][c] = *row.get(i).unwrap_or(&0); }
            }
        }
        5 => { // Dồn sang phải
            for r in 1..ROWS - 1 {
                let mut row: Vec<u8> = (1..COLS - 1).filter_map(|c| if b[r][c] != 0 { Some(b[r][c]) } else { None }).collect();
                for c in (1..COLS - 1).rev() { b[r][c] = row.pop().unwrap_or(0); }
            }
        }
        _ => {}
    }
}

fn new_board() -> [[u8; COLS]; ROWS] {
    let mut b = [[0u8; COLS]; ROWS];
    let mut v = Vec::new();
    for i in 0..((ROWS - 2) * (COLS - 2) / 2) { let k = (i % NUM_PKM + 1) as u8; v.extend_from_slice(&[k, k]); }
    rand::srand(macroquad::miniquad::date::now() as u64);
    for i in (1..v.len()).rev() { v.swap(i, rand::gen_range(0, i + 1)); }
    let mut idx = 0;
        for r in 1..ROWS - 1 { for c in 1..COLS - 1 { b[r][c] = v[idx]; idx += 1; } }
    b
}

fn shuffle(b: &mut [[u8; COLS]; ROWS]) {
    let mut v = Vec::new();
    for r in 1..ROWS - 1 { for c in 1..COLS - 1 { if b[r][c] != 0 { v.push(b[r][c]); } } }
    for i in (1..v.len()).rev() { v.swap(i, rand::gen_range(0, i + 1)); }
    let mut idx = 0;
    for r in 1..ROWS - 1 { for c in 1..COLS - 1 { if b[r][c] != 0 { b[r][c] = v[idx]; idx += 1; } } }
}

fn find_path(b: &[[u8; COLS]; ROWS], s: (usize, usize), e: (usize, usize)) -> Option<Vec<(usize, usize)>> {
    let dirs = [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)];
    let mut vis = [[[false; 4]; COLS]; ROWS];
    let mut q = VecDeque::new();
    for (d, &(dr, dc)) in dirs.iter().enumerate() {
        let (nr, nc) = (s.0 as isize + dr, s.1 as isize + dc);
        if nr >= 0 && nr < ROWS as isize && nc >= 0 && nc < COLS as isize {
            let (nr, nc) = (nr as usize, nc as usize);
            if (nr, nc) == e || b[nr][nc] == 0 { vis[nr][nc][d] = true; q.push_back((nr, nc, d, 0, vec![s, (nr, nc)])); }
        }
    }
    while let Some((r, c, d, t, p)) = q.pop_front() {
        if (r, c) == e { return Some(p); }
        for (nd, &(dr, dc)) in dirs.iter().enumerate() {
            let nt = if nd == d { t } else { t + 1 };
            if nt > 2 { continue; }
            let (nr, nc) = (r as isize + dr, c as isize + dc);
            if nr >= 0 && nr < ROWS as isize && nc >= 0 && nc < COLS as isize {
                let (nr, nc) = (nr as usize, nc as usize);
                if ((nr, nc) == e || b[nr][nc] == 0) && !vis[nr][nc][nd] {
                    vis[nr][nc][nd] = true;
                    let mut np = p.clone(); np.push((nr, nc));
                    q.push_back((nr, nc, nd, nt, np));
                }
            }
        }
    }
    None
}

    
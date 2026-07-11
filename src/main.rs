use laer_image_concept::image::Image;
use laer_image_concept::color::Color;

fn pos(x: usize, y: usize, z: usize) -> (usize, usize) {
    (90 - 6 * x + 6 * y + 0 * z, 120 + 2 * x + 2 * y - 8 * z)
}

fn main() {
    let atom = Image::open("atom.png").unwrap();

    let mut target = Image::new(191, 191, Color::default());
    let mut frame = [[[false; 16]; 16]; 16];
    frame[0][0][0] = true;
    frame[1][0][0] = true;
    frame[0][2][0] = true;
    frame[0][0][3] = true;
    for z in 0..16 {
        for y in 0..16 {
            for x in 0..16 {
                if frame[z][y][x] {
                    let (pos_x, pos_y) = pos(x, y, z);
                    let _ = target.mix(&atom, pos_x, pos_y);
                }
            }
        }
    }

    let _ = target.save("output.png");
    let _ = target.show();
}

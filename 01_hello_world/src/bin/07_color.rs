use std::fmt::{self, Display, Formatter};

struct City {
    name: &'static str,
    lat: f32, // 纬度
    lon: f32, // 经度
}

impl Display for City {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let lat_c = if self.lat >= 0.0 { 'N' } else { 'S' };
        let lon_c = if self.lon >= 0.0 { 'E' } else { 'W' };

        // {:.3} 表示浮点数保留 3 位小数
        write!(
            f,
            "{}: {:.3}°{} {:.3}°{}",
            self.name,
            self.lat.abs(),// abs() 方法返回浮点数的绝对值，确保纬度和经度都是正数
            lat_c,
            self.lon.abs(),
            lon_c
        )
    }
}

#[derive(Debug)]
struct Color {
    red: u8,
    green: u8,
    blue: u8,
}

impl Display for Color {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        // 使用 Display 格式化输出 RGB 值
        write!(
            f,
            "RGB ({}, {}, {}) 0x{:02X}{:02X}{:02X}",
            self.red, self.green, self.blue, self.red, self.green, self.blue
        )
        // 0x{:02X} 表示将整数格式化为两位十六进制数，不足两位前面补零，并且使用大写字母 A-F。
        // 0:占位符，2:宽度，X:大写十六进制 x:小写十六进制 
        // 如果是octal(八进制)就是 0o{:o}，如果是二进制就是 0b{:b}
    }
}

fn main() {
    for city in [
        City { name: "Dublin", lat: 53.347778, lon: -6.259722 },
        City { name: "Oslo", lat: 59.95, lon: 10.75 },
        City { name: "Vancouver", lat: 49.25, lon: -123.1 },
    ] {
        println!("{}", city);
    }

    for color in [
        Color { red: 128, green: 255, blue: 90 },
        Color { red: 0, green: 3, blue: 254 },
        Color { red: 0, green: 0, blue: 0 },
    ] {
        println!("{}", color);
    }

    /*
    上面语法类比
    let colors = [
        Color { red: 128, green: 255, blue: 90 },
        Color { red: 0, green: 3, blue: 254 },
    ];
    for color in colors {
        // ...
    }
    */
}
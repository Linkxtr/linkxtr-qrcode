use std::str::FromStr;

use linkxtr_qrcode::colors::{Cmyk, ColorValue, Gray, Rgb};
use linkxtr_qrcode::enums::{
    ColorModel, ErrorCorrectionLevel, EyeStyle, Format, GradientType, Style,
};

#[test]
fn rgb_hex_csv_and_conversions() {
    let hex6 = Rgb::from_hex("#ff5600").unwrap();
    assert_eq!(hex6, Rgb::new(255, 86, 0));
    assert_eq!(hex6.to_hex(), "#ff5600");
    assert_eq!(hex6.to_css(), "rgb(255, 86, 0)");

    let hex3 = Rgb::from_hex("f50").unwrap();
    assert_eq!(hex3, Rgb::new(255, 85, 0));

    let csv = Rgb::from_str("10, 20, 30, 50").unwrap();
    assert_eq!(csv, Rgb::with_alpha(10, 20, 30, 50).unwrap());
    assert_eq!(csv.to_css(), "rgba(10, 20, 30, 0.50)");

    assert!(Rgb::from_hex("#12345").is_err());
    assert!(Rgb::from_hex("#gggggg").is_err());
    assert!(Rgb::with_alpha(0, 0, 0, 101).is_err());
    assert!(Rgb::from_str("300,0,0").is_err());
}

#[test]
fn cmyk_gray_and_color_value_conversions() {
    let cmyk = Cmyk::new(0, 100, 100, 0).unwrap();
    assert_eq!(cmyk.to_rgb(), Rgb::new(255, 0, 0));
    assert!(Cmyk::new(101, 0, 0, 0).is_err());

    let black_gray = Gray::new(0).unwrap();
    assert_eq!(black_gray.to_rgb(), Rgb::new(0, 0, 0));
    assert_eq!(black_gray.to_cmyk(), Cmyk::new(0, 0, 0, 100).unwrap());

    let white_gray = Gray::new(100).unwrap();
    assert_eq!(white_gray.to_rgb(), Rgb::new(255, 255, 255));
    assert!(Gray::new(101).is_err());

    let val: ColorValue = cmyk.into();
    assert_eq!(val.to_rgb(), Rgb::new(255, 0, 0));
    assert_eq!(val.to_css(), "rgb(255, 0, 0)");
}

#[test]
fn enums_parse_display_and_mime_types() {
    assert_eq!(Format::from_str("SVG").unwrap(), Format::Svg);
    assert_eq!(Format::from_str("png").unwrap(), Format::Png);
    assert_eq!(Format::from_str("eps").unwrap(), Format::Eps);
    assert_eq!(Format::from_str("webp").unwrap(), Format::Webp);
    assert_eq!(Format::from_str("jpg").unwrap(), Format::Jpeg);
    assert_eq!(Format::from_str("bmp").unwrap(), Format::Bmp);
    assert!(Format::from_str("tiff").is_err());

    assert_eq!(Format::Svg.mime_type(), "image/svg+xml");
    assert_eq!(Format::Png.mime_type(), "image/png");
    assert_eq!(Format::Eps.mime_type(), "application/postscript");
    assert_eq!(Format::Webp.mime_type(), "image/webp");
    assert_eq!(Format::Jpeg.mime_type(), "image/jpeg");
    assert_eq!(Format::Bmp.mime_type(), "image/bmp");

    assert_eq!(
        ErrorCorrectionLevel::from_str("h").unwrap(),
        ErrorCorrectionLevel::High
    );
    assert_eq!(ErrorCorrectionLevel::Quartile.to_string(), "Q");
    assert!(ErrorCorrectionLevel::from_str("Z").is_err());

    assert_eq!(Style::from_str("dot").unwrap(), Style::Dot);
    assert_eq!(Style::Round.to_string(), "round");
    assert!(Style::from_str("hexagon").is_err());

    assert_eq!(EyeStyle::from_str("rounded").unwrap(), EyeStyle::Rounded);
    assert_eq!(EyeStyle::from_str("pointy").unwrap(), EyeStyle::Rounded);
    assert_eq!(EyeStyle::Circle.to_string(), "circle");
    assert!(EyeStyle::from_str("star").is_err());

    assert_eq!(
        GradientType::from_str("inverse_diagonal").unwrap(),
        GradientType::InverseDiagonal
    );
    assert_eq!(GradientType::Radial.to_string(), "radial");
    assert!(GradientType::from_str("conic").is_err());

    assert_eq!(ColorModel::from_str("cmyk").unwrap(), ColorModel::Cmyk);
    assert_eq!(ColorModel::Gray.to_string(), "gray");
    assert!(ColorModel::from_str("hsl").is_err());
}

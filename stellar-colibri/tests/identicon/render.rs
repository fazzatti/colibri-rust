use super::*;
fn decode(bytes: &[u8]) -> Vec<u8> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    assert_eq!(info.bit_depth, png::BitDepth::Eight);
    pixels.truncate(info.buffer_size());
    pixels
}
fn captured(i: usize) -> Vec<u8> {
    let v = &corpus()["vectors"][i];
    let data = STANDARD.decode(v["pngBase64"].as_str().unwrap()).unwrap();
    assert_eq!(hex::encode(stellar_colibri::hash(&data)), v["sha256"]);
    decode(&data)
}
fn raster(svg: String) -> Vec<u8> {
    let tree = resvg::usvg::Tree::from_data(svg.as_bytes(), &Default::default()).unwrap();
    let dim = tree.size().to_int_size();
    let mut pixels = resvg::tiny_skia::Pixmap::new(dim.width(), dim.height()).unwrap();
    resvg::render(&tree, Default::default(), &mut pixels.as_mut());
    pixels.take()
}

#[test]
fn shared_payload_over_all_formats() {
    let a = icon();
    let b = generate_identicon(&contract(KEY)).unwrap();
    let opt = IdenticonOptions::default();
    assert_eq!(a.to_png(&opt).unwrap(), b.to_png(&opt).unwrap());
    assert_eq!(a.to_svg(&opt).unwrap(), b.to_svg(&opt).unwrap());
    assert_eq!(
        a.to_data_url(Format::Svg, &opt).unwrap(),
        b.to_data_url(Format::Svg, &opt).unwrap()
    );
    assert_eq!(
        a.to_data_url(Format::Png, &opt).unwrap(),
        b.to_data_url(Format::Png, &opt).unwrap()
    )
}

#[test]
fn deterministic_defaults() {
    let id = icon();
    let opt = IdenticonOptions::default();
    let svg = id.to_svg(&opt).unwrap();
    assert!(svg.starts_with("<svg xmlns="));
    assert!(svg.contains(r#"width="210" height="210" viewBox="0 0 210 210""#));
    assert!(svg.contains(r#"fill="rgb(204,98,61)""#));
    assert_eq!(id.to_svg(&opt).unwrap(), svg);
    assert_eq!(id.to_png(&opt).unwrap(), icon().to_png(&opt).unwrap());
}

#[test]
fn png_url_contains_exact_bytes() {
    let data = icon().data_url_from_json(&json!({"format":"png"})).unwrap();
    let bytes = STANDARD
        .decode(data.strip_prefix("data:image/png;base64,").unwrap())
        .unwrap();
    assert_eq!(bytes, icon().to_png(&Default::default()).unwrap())
}

#[test]
fn svg_url_contains_exact_bytes() {
    let data = icon().data_url_from_json(&json!({"format":"svg"})).unwrap();
    let bytes = STANDARD
        .decode(data.strip_prefix("data:image/svg+xml;base64,").unwrap())
        .unwrap();
    assert_eq!(
        bytes,
        icon().to_svg(&Default::default()).unwrap().as_bytes()
    )
}

#[test]
fn user_palette_preserves_color() {
    let id = icon();
    let opt = IdenticonOptions {
        saturation: 0.,
        value: 1.,
        ..Default::default()
    };
    let svg = id.to_svg(&opt).unwrap();
    assert!(svg.contains("rgb(255,255,255)"));
    assert_eq!(id.color().rgb(), [204, 98, 61]);
    assert_eq!(opt.value, 1.);
    assert!(
        id.to_svg(&IdenticonOptions {
            value: 0.,
            ..opt.clone()
        })
        .unwrap()
        .contains("rgb(0,0,0)")
    );
    assert!(
        id.to_svg(&IdenticonOptions {
            saturation: 1.,
            ..opt
        })
        .unwrap()
        .contains("rgb(255,66,0)")
    )
}

#[test]
fn boundaries() {
    let opt = IdenticonOptions {
        size: 7,
        ..Default::default()
    };
    assert_eq!(decode(&icon().to_png(&opt).unwrap()).len(), 196);
    assert_eq!(
        decode(
            &icon()
                .to_png(&IdenticonOptions {
                    size: 9,
                    padding: 1,
                    ..opt
                })
                .unwrap()
        )
        .len(),
        324
    );
    let opt = IdenticonOptions::try_from(&json!({"size":4096,"background":"#aBcDeF"})).unwrap();
    let svg = icon().to_svg(&opt).unwrap();
    assert!(svg.contains(r#"width="4096""#));
    assert!(svg.contains("rgb(171,205,239)"))
}

#[test]
fn captured_contract_pixels() {
    let png = Identicon::new(&contract(KEY))
        .unwrap()
        .to_png(&Default::default())
        .unwrap();
    assert!(decode(&png) == captured(0))
}

#[test]
fn second_contract_pixels() {
    let png = Identicon::new(&contract(OTHER))
        .unwrap()
        .to_png(&Default::default())
        .unwrap();
    assert!(decode(&png) == captured(1))
}

#[test]
fn captured_account_pixels() {
    let png = icon().to_png(&Default::default()).unwrap();
    assert!(decode(&png) == captured(0))
}

#[test]
fn second_account_pixels() {
    let png = Identicon::new(OTHER)
        .unwrap()
        .to_png(&Default::default())
        .unwrap();
    assert!(decode(&png) == captured(1))
}

#[test]
fn svg_matches_capture() {
    let svg = icon().to_svg(&Default::default()).unwrap();
    assert!(raster(svg) == captured(0))
}

#[test]
fn uneven_svg_with_padding_and_background() {
    let opt = IdenticonOptions {
        size: 93,
        padding: 3,
        background: "#121F9C".into(),
        saturation: 0.32,
        value: 0.81,
    };
    let svg = icon().to_svg(&opt).unwrap();
    assert!(raster(svg) == decode(&icon().to_png(&opt).unwrap()))
}

#[test]
fn smallest_svg_with_transparency() {
    let opt = IdenticonOptions {
        size: 7,
        ..Default::default()
    };
    assert_eq!(
        raster(icon().to_svg(&opt).unwrap()),
        decode(&icon().to_png(&opt).unwrap())
    )
}

#[test]
fn transparent_pixels() {
    let opt = IdenticonOptions {
        size: 9,
        padding: 1,
        ..Default::default()
    };
    let data = decode(&icon().to_png(&opt).unwrap());
    assert_eq!(&data[..4], &[0; 4]);
    assert_eq!(&data[40..44], &[204, 98, 61, 255]);
    assert_eq!(&data[52..56], &[0; 4]);
}

#[test]
fn background_pixels() {
    let opt = IdenticonOptions {
        size: 9,
        padding: 1,
        background: "#010203".into(),
        ..Default::default()
    };
    let data = decode(&icon().to_png(&opt).unwrap());
    assert_eq!(&data[..4], &[1, 2, 3, 255]);
    assert_eq!(&data[40..44], &[204, 98, 61, 255]);
    assert_eq!(&data[52..56], &[1, 2, 3, 255]);
}

#[test]
fn full_size_rgba() {
    let opt = IdenticonOptions {
        size: 4096,
        background: "#0c12ef".into(),
        ..Default::default()
    };
    let id = Identicon::new(&account_id([255; 32]).to_string()).unwrap();
    let data = decode(&id.to_png(&opt).unwrap());
    assert_eq!(data.len(), 4096 * 4096 * 4);
    assert!(data.chunks_exact(4).all(|px| px == [204, 61, 61, 255]))
}

#[test]
fn svg_function_equals_method_for_full_palette() {
    let opt = IdenticonOptions {
        size: 122,
        padding: 5,
        ..Default::default()
    };
    assert!(
        hues()
            .flat_map(|key| [contract(&key), key])
            .all(|k| stellar_colibri::identicon_svg(&k, &opt).unwrap()
                == Identicon::new(&k).unwrap().to_svg(&opt).unwrap())
    )
}

//! Independent Poppler receipts for the actual PDF returned by DocumentsUI.
use super::android_word_acceptance::host;
use std::{fs, path::Path, process::Command};

fn ppm(input: &[u8]) -> Result<(usize, usize, &[u8]), String> {
    let mut i = 0;
    let mut header = Vec::new();
    while header.len() < 4 {
        while input.get(i).is_some_and(u8::is_ascii_whitespace) {
            i += 1;
        }
        if input.get(i) == Some(&b'#') {
            i += input[i..]
                .iter()
                .position(|b| *b == b'\n')
                .ok_or("No PPM comment terminator")?
                + 1;
            continue;
        }
        let n = input
            .get(i..)
            .and_then(|s| s.iter().position(u8::is_ascii_whitespace))
            .ok_or("Truncated PPM header")?;
        header.push(std::str::from_utf8(&input[i..i + n]).map_err(|e| e.to_string())?);
        i += n;
    }
    if header[0] != "P6" || header[3] != "255" {
        return Err("Expected 8-bit RGB page rendering".into());
    }
    i += if input.get(i..i + 2) == Some(b"\r\n") {
        2
    } else {
        1
    };
    let w = header[1].parse::<usize>().map_err(|e| e.to_string())?;
    let h = header[2].parse::<usize>().map_err(|e| e.to_string())?;
    let data = input.get(i..).ok_or("Truncated PPM")?;
    if w.checked_mul(h).and_then(|n| n.checked_mul(3)) != Some(data.len()) {
        return Err("Incomplete page raster".into());
    }
    Ok((w, h, data))
}

fn page_graphics(data: &[u8]) -> Result<String, String> {
    let (w, h, bytes) = ppm(data)?;
    if !(594..=597).contains(&w) || !(841..=844).contains(&h) {
        return Err(format!("DOCX paper geometry changed: {w}x{h}"));
    }
    let mut bounds = [(w, h, 0, 0, 0usize); 2];
    for (i, c) in bytes.chunks_exact(3).enumerate() {
        let color = if c[0] > 160 && c[1] < 75 && c[2] < 90 {
            0
        } else if c[0] < 65 && c[1] > 118 && c[2] > 44 && c[2] < 130 {
            1
        } else {
            continue;
        };
        let (x, y) = (i % w, i / w);
        let b = &mut bounds[color];
        b.0 = b.0.min(x);
        b.1 = b.1.min(y);
        b.2 = b.2.max(x);
        b.3 = b.3.max(y);
        b.4 += 1;
    }
    let [red, green] = bounds;
    // The OOXML drawing specifies a 120 by 60 point picture with two equal
    // colour fields. Count solid interior pixels, compare geometry and position.
    if [red, green].iter().any(|b| {
        b.4 < 3100
            || !(57..=63).contains(&(b.2.saturating_sub(b.0) + 1))
            || !(57..=63).contains(&(b.3.saturating_sub(b.1) + 1))
    }) || red.0.abs_diff(54) > 2
        || green.0.abs_diff(red.2 + 1) > 3
        || green.1.abs_diff(red.1) > 2
    {
        return Err(format!(
            "Image missing, scaled, displaced or clipped: {bounds:?}"
        ));
    }
    let dark = |x: usize, y: usize| {
        let c = &bytes[(w * y + x) * 3..][..3];
        c[0].abs_diff(c[1]) <= 5 && c[0].abs_diff(c[2]) <= 5 && c[0] < 220
    };
    let mut longest = 0;
    let mut run = 0;
    for y in 54..red.1 {
        if (53..=55).any(|x| dark(x, y)) && (183..=185).any(|x| dark(x, y)) {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    if longest < 12 {
        return Err("Missing 130-point table borders above the embedded image".into());
    }
    Ok(format!("page_points={w}x{h}\nimage_red_bounds={red:?}\nimage_green_bounds={green:?}\ntable_parallel_border_points={longest}\n"))
}

pub(super) fn verify(root: &Path, pdf: &Path, heading: &str, second: &str) -> Result<(), String> {
    let extract = |page: &str| -> Result<String, String> {
        let bytes = host(
            Command::new("pdftotext")
                .args(["-f", page, "-l", page, "-layout", "-enc", "UTF-8"])
                .arg(pdf)
                .arg("-"),
        )?;
        Ok(String::from_utf8(bytes)
            .map_err(|e| e.to_string())?
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect())
    };
    let first = extract("1")?;
    let next = extract("2")?;
    let marker = second
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>();
    if !first.contains(heading)
        || !first.contains("证据表格Table207")
        || first.contains(&marker)
        || !next.contains(&marker)
    {
        return Err(
            "Independent PDF text did not respect the authored page break and multilingual content"
                .into(),
        );
    }
    let images = host(Command::new("pdfimages").arg("-list").arg(pdf))?;
    fs::write(root.join("pdf_images.txt"), &images).map_err(|e| e.to_string())?;
    if !String::from_utf8_lossy(&images).lines().any(|l| {
        let v = l.split_whitespace().collect::<Vec<_>>();
        v.first() == Some(&"1") && v.get(2..5) == Some(&["image", "32", "16"])
    }) {
        return Err("PDF contains no original 32x16-pixel image on page one".into());
    }
    let word_boxes = root.join("pdf_word_boxes.xhtml");
    host(
        Command::new("pdftotext")
            .args(["-bbox", "-enc", "UTF-8"])
            .arg(pdf)
            .arg(&word_boxes),
    )?;
    let word_height = |word: &str| -> Result<f32, String> {
        if !word.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err("Invalid fixture word".into());
        }
        let base = format!("(//*[local-name()='word' and .='{word}'])[1]");
        let expr = format!("number({base}/@yMax)-number({base}/@yMin)");
        let value = host(
            Command::new("xmllint")
                .args(["--nonet", "--xpath", &expr])
                .arg(&word_boxes),
        )?;
        String::from_utf8(value)
            .map_err(|e| e.to_string())?
            .trim()
            .parse()
            .map_err(|_| "Invalid PDF glyph bounds".into())
    };
    let title_height = word_height(heading)?;
    let body_height = word_height("History")?;
    if !(body_height > 0.0 && title_height > body_height * 1.25) {
        return Err(format!(
            "Title/body type sizes were not preserved: {title_height}/{body_height}"
        ));
    }
    let fonts = host(Command::new("pdffonts").arg(pdf))?;
    fs::write(root.join("pdf_fonts.txt"), &fonts).map_err(|e| e.to_string())?;
    // Columns from the right are obj ID, generation, and before them 'uni',
    // 'sub' and 'emb'. Font names differ between Android API levels.
    if !String::from_utf8_lossy(&fonts).lines().skip(2).any(|line| {
        let v = line.split_whitespace().rev().collect::<Vec<_>>();
        v.get(2) == Some(&"yes") && v.get(4) == Some(&"yes")
    }) {
        return Err("Independent reader found no embedded Unicode-mapped font".into());
    }
    let prefix = root.join("pdf_page_1");
    host(
        Command::new("pdftoppm")
            .args(["-f", "1", "-l", "1", "-r", "72", "-singlefile"])
            .arg(pdf)
            .arg(&prefix),
    )?;
    let receipt =
        page_graphics(&fs::read(prefix.with_extension("ppm")).map_err(|e| e.to_string())?)?;
    let receipt = format!("{receipt}title_height={title_height}\nbody_height={body_height}\n");
    fs::write(root.join("pdf_layout.txt"), &receipt).map_err(|e| e.to_string())?;
    println!("Word PDF verified with independent page text, fonts, images and raster geometry.\n{receipt}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn incomplete_or_text_only_raster_cannot_attest_to_table_and_drawing() {
        assert!(ppm(b"P6\n32 16\n255\n0").is_err());
        let mut page = b"P6\n# page\n595 842\n255\n".to_vec();
        page.resize(page.len() + 595 * 842 * 3, 255);
        assert!(page_graphics(&page).is_err());
    }
}

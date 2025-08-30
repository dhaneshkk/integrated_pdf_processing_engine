use pdfium_render::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Attempt to bind to local library first, otherwise fallback to system
    let bindings = Pdfium::bind_to_library(
        Pdfium::pdfium_platform_library_name_at_path("./lib"),
    ).or_else(|_| Pdfium::bind_to_system_library())?; // <-- or_else on Result, not Box

    let pdfium = Pdfium::new(bindings);

    // Load PDF
    let doc = pdfium.load_pdf_from_file("/home/ubuntu/leptless/BED2EDD3-323E-4F64-8492-F93310367128.pdf", None)?;
    println!("PDF has {} pages", doc.pages().len());

    let mut needs_ocr = false;

    for (i, page) in doc.pages().iter().enumerate() {
        let text = page.text()?;
        if text.is_empty() {
            println!("Page {} has no text. Might need OCR.", i + 1);
            needs_ocr = true;
        } else {
            println!("Page {} has text.", i + 1);
        }
    }

    if needs_ocr {
        println!("⚠️ Some pages may need OCR.");
    } else {
        println!("✅ PDF contains extractable text. OCR not required.");
    }

    Ok(())
}

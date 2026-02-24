#!/usr/bin/env python3
"""
Advanced OCR Capturable Executable using pytesseract

This script performs OCR with preprocessing, confidence scoring,
and language detection. Suitable for production OCR pipelines.

Usage:
    ./ocr-pytesseract.surveilr[json].py <image-or-pdf-file> [language]

Requirements:
    pip install pytesseract Pillow pdf2image

Output: JSON with OCR text, confidence, preprocessing metadata
"""

import sys
import json
import hashlib
import os
from datetime import datetime, timezone
from pathlib import Path
from typing import Dict, Any, Optional

try:
    import pytesseract
    from PIL import Image, ImageEnhance, ImageFilter
    PYTESSERACT_AVAILABLE = True
except ImportError:
    PYTESSERACT_AVAILABLE = False
    print(json.dumps({
        "error": "pytesseract or Pillow not installed",
        "success": False,
        "install_command": "pip install pytesseract Pillow pdf2image"
    }), file=sys.stderr)
    sys.exit(1)

try:
    from pdf2image import convert_from_path
    PDF_SUPPORT = True
except ImportError:
    PDF_SUPPORT = False


def preprocess_image(image: Image.Image, enhance: bool = True) -> Image.Image:
    """
    Preprocess image to improve OCR accuracy

    Args:
        image: PIL Image object
        enhance: Whether to apply enhancement filters

    Returns:
        Preprocessed PIL Image
    """
    # Convert to grayscale
    if image.mode != 'L':
        image = image.convert('L')

    if enhance:
        # Increase contrast
        enhancer = ImageEnhance.Contrast(image)
        image = enhancer.enhance(1.5)

        # Increase sharpness
        enhancer = ImageEnhance.Sharpness(image)
        image = enhancer.enhance(1.5)

        # Apply slight blur to reduce noise
        image = image.filter(ImageFilter.MedianFilter(size=3))

    return image


def calculate_confidence(ocr_data: Dict) -> Dict[str, float]:
    """Calculate OCR confidence statistics"""
    confidences = [
        int(conf) for conf in ocr_data['conf']
        if str(conf) != '-1' and str(conf).strip()
    ]

    if not confidences:
        return {
            "average": 0.0,
            "min": 0.0,
            "max": 0.0
        }

    return {
        "average": round(sum(confidences) / len(confidences), 2),
        "min": float(min(confidences)),
        "max": float(max(confidences))
    }


def process_image_file(
    file_path: Path,
    language: str = 'eng',
    preprocess: bool = True
) -> Dict[str, Any]:
    """
    Process a single image file with OCR

    Args:
        file_path: Path to image file
        language: Tesseract language code (e.g., 'eng', 'fra', 'deu')
        preprocess: Whether to apply preprocessing

    Returns:
        Dictionary with OCR results and metadata
    """
    # Load image
    image = Image.open(file_path)
    original_size = image.size

    # Preprocess if requested
    if preprocess:
        image = preprocess_image(image)

    # Get file metadata
    file_stats = file_path.stat()
    file_size = file_stats.st_size
    file_hash = hashlib.sha256(file_path.read_bytes()).hexdigest()

    # Perform OCR
    try:
        ocr_text = pytesseract.image_to_string(image, lang=language)

        # Get detailed OCR data for confidence scoring
        ocr_data = pytesseract.image_to_data(
            image,
            lang=language,
            output_type=pytesseract.Output.DICT
        )

        confidence_stats = calculate_confidence(ocr_data)

        return {
            "success": True,
            "file_path": str(file_path),
            "file_type": "image",
            "file_size": file_size,
            "file_hash": file_hash,
            "image_dimensions": {
                "width": original_size[0],
                "height": original_size[1]
            },
            "ocr_text": ocr_text,
            "confidence_score": confidence_stats["average"],
            "confidence_min": confidence_stats["min"],
            "confidence_max": confidence_stats["max"],
            "language": language,
            "preprocessing_applied": preprocess,
            "ocr_tool": "pytesseract",
            "tool_version": str(pytesseract.get_tesseract_version()),
            "processed_at": datetime.now(timezone.utc).isoformat().replace('+00:00', 'Z'),
            "char_count": len(ocr_text),
            "word_count": len(ocr_text.split()),
            "line_count": len(ocr_text.splitlines())
        }

    except Exception as e:
        return {
            "success": False,
            "file_path": str(file_path),
            "error": str(e),
            "processed_at": datetime.now(timezone.utc).isoformat().replace('+00:00', 'Z')
        }


def process_pdf_file(
    file_path: Path,
    language: str = 'eng',
    preprocess: bool = True,
    max_pages: Optional[int] = None
) -> Dict[str, Any]:
    """
    Process a PDF file with OCR

    Args:
        file_path: Path to PDF file
        language: Tesseract language code
        preprocess: Whether to apply preprocessing
        max_pages: Maximum number of pages to process (None = all)

    Returns:
        Dictionary with OCR results and metadata
    """
    if not PDF_SUPPORT:
        return {
            "success": False,
            "file_path": str(file_path),
            "error": "pdf2image not installed. Install with: pip install pdf2image",
            "processed_at": datetime.now(timezone.utc).isoformat().replace('+00:00', 'Z')
        }

    try:
        # Convert PDF to images
        images = convert_from_path(file_path)

        if max_pages:
            images = images[:max_pages]

        # Process each page
        all_text = []
        total_confidence = []

        for page_num, image in enumerate(images, start=1):
            if preprocess:
                image = preprocess_image(image)

            page_text = pytesseract.image_to_string(image, lang=language)
            all_text.append(f"--- Page {page_num} ---\n{page_text}")

            # Get confidence for this page
            ocr_data = pytesseract.image_to_data(
                image,
                lang=language,
                output_type=pytesseract.Output.DICT
            )
            confidence_stats = calculate_confidence(ocr_data)
            total_confidence.append(confidence_stats["average"])

        # Combine results
        combined_text = "\n\n".join(all_text)
        avg_confidence = round(sum(total_confidence) / len(total_confidence), 2) if total_confidence else 0.0

        # Get file metadata
        file_stats = file_path.stat()
        file_size = file_stats.st_size
        file_hash = hashlib.sha256(file_path.read_bytes()).hexdigest()

        return {
            "success": True,
            "file_path": str(file_path),
            "file_type": "pdf",
            "file_size": file_size,
            "file_hash": file_hash,
            "page_count": len(images),
            "pages_processed": len(images),
            "ocr_text": combined_text,
            "confidence_score": avg_confidence,
            "language": language,
            "preprocessing_applied": preprocess,
            "ocr_tool": "pytesseract",
            "tool_version": str(pytesseract.get_tesseract_version()),
            "processed_at": datetime.now(timezone.utc).isoformat().replace('+00:00', 'Z'),
            "char_count": len(combined_text),
            "word_count": len(combined_text.split()),
            "line_count": len(combined_text.splitlines())
        }

    except Exception as e:
        return {
            "success": False,
            "file_path": str(file_path),
            "error": str(e),
            "processed_at": datetime.now(timezone.utc).isoformat().replace('+00:00', 'Z')
        }


def main():
    """Main entry point"""
    if not PYTESSERACT_AVAILABLE:
        sys.exit(1)

    # Parse arguments
    if len(sys.argv) < 2:
        print(json.dumps({
            "error": "Usage: ocr-pytesseract.surveilr[json].py <file> [language]",
            "success": False
        }), file=sys.stderr)
        sys.exit(1)

    file_path = Path(sys.argv[1])
    language = sys.argv[2] if len(sys.argv) > 2 else 'eng'

    # Validate file exists
    if not file_path.exists():
        print(json.dumps({
            "error": f"File not found: {file_path}",
            "success": False
        }), file=sys.stderr)
        sys.exit(1)

    # Detect file type and process
    file_ext = file_path.suffix.lower()

    if file_ext == '.pdf':
        result = process_pdf_file(file_path, language=language, preprocess=True)
    elif file_ext in ['.jpg', '.jpeg', '.png', '.tiff', '.tif', '.bmp', '.gif', '.webp']:
        result = process_image_file(file_path, language=language, preprocess=True)
    else:
        result = {
            "success": False,
            "file_path": str(file_path),
            "error": f"Unsupported file type: {file_ext}",
            "supported_types": [".jpg", ".jpeg", ".png", ".tiff", ".tif", ".bmp", ".gif", ".webp", ".pdf"],
            "processed_at": datetime.now(timezone.utc).isoformat().replace('+00:00', 'Z')
        }

    # Output JSON
    print(json.dumps(result, indent=2, ensure_ascii=False))


if __name__ == '__main__':
    main()

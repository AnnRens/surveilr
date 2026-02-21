#!/bin/bash
set -e

# Script to download Tesseract trained data files for OCR support

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
TESSDATA_DIR="$PROJECT_ROOT/support/tessdata"

echo "📦 Downloading Tesseract trained data files..."
echo "Target directory: $TESSDATA_DIR"

# Create tessdata directory
mkdir -p "$TESSDATA_DIR"

# Download English language data (fast variant, ~1.8MB)
if [ ! -f "$TESSDATA_DIR/eng.traineddata" ]; then
    echo "⬇️  Downloading eng.traineddata..."
    curl -L -o "$TESSDATA_DIR/eng.traineddata" \
        https://github.com/tesseract-ocr/tessdata_fast/raw/main/eng.traineddata
    echo "✅ Downloaded eng.traineddata"
else
    echo "✅ eng.traineddata already exists"
fi

# Download orientation and script detection data (required, ~10MB)
if [ ! -f "$TESSDATA_DIR/osd.traineddata" ]; then
    echo "⬇️  Downloading osd.traineddata..."
    curl -L -o "$TESSDATA_DIR/osd.traineddata" \
        https://github.com/tesseract-ocr/tessdata_fast/raw/main/osd.traineddata
    echo "✅ Downloaded osd.traineddata"
else
    echo "✅ osd.traineddata already exists"
fi

echo ""
echo "✨ Tessdata download complete!"
echo "Location: $TESSDATA_DIR"
echo ""
echo "Files downloaded:"
ls -lh "$TESSDATA_DIR"/*.traineddata 2>/dev/null || echo "No traineddata files found"

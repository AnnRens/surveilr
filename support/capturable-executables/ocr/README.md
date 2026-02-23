# OCR Integration with surveilr

This directory contains Capturable Executables for performing OCR (Optical Character Recognition) on images and scanned PDFs using surveilr.

## Why Capturable Executables?

Using Capturable Executables for OCR provides:
- **No build complexity**: No Rust dependencies or OS compatibility issues
- **User choice**: Use any OCR tool (Tesseract, cloud APIs, custom solutions)
- **Sidecar-friendly**: Perfect for containerized deployments
- **Easy customization**: Modify preprocessing, language selection, or output format

## Installation

### 1. Install Tesseract OCR

**Ubuntu/Debian:**
```bash
sudo apt-get update
sudo apt-get install -y tesseract-ocr
```

**macOS:**
```bash
brew install tesseract
```

**Verify installation:**
```bash
tesseract --version
```

### 2. Install jq (optional, for JSON formatting)

**Ubuntu/Debian:**
```bash
sudo apt-get install -y jq
```

**macOS:**
```bash
brew install jq
```

## Usage

### Option 1: Direct Execution

```bash
# Process a single image
./support/capturable-executables/ocr/ocr-tesseract.surveilr[json].sh support/test-fixtures/downloader.jpeg

# View formatted output
./support/capturable-executables/ocr/ocr-tesseract.surveilr[json].sh support/test-fixtures/downloader.jpeg | jq .
```

### Option 2: Environment Variable (Recommended for surveilr ingestion)

Create a `.env` file:
```bash
OCR_FILE_PATH=support/test-fixtures/downloader.jpeg
```

Then run:
```bash
OCR_FILE_PATH=support/test-fixtures/downloader.jpeg \
  ./support/capturable-executables/ocr/ocr-tesseract.surveilr[json].sh
```

### Option 3: surveilr Ingestion

```bash
# Set environment variable and ingest
cd support/capturable-executables/ocr
OCR_FILE_PATH=../../../support/test-fixtures/downloader.jpeg \
  surveilr ingest files -r 'ocr-tesseract.surveilr[json].sh'
```

## Testing

### Test OCR extraction

```bash
# Make script executable
chmod +x support/capturable-executables/ocr/ocr-tesseract.surveilr[json].sh

# Test with sample image
OCR_FILE_PATH=support/test-fixtures/downloader.jpeg \
  ./support/capturable-executables/ocr/ocr-tesseract.surveilr[json].sh | jq .
```

**Expected output:**
```json
{
  "success": true,
  "file_path": "support/test-fixtures/downloader.jpeg",
  "file_type": "image",
  "file_size": 54420,
  "file_hash": "fe461353157ab9c501c0c1617ca95d5e799c5539eec175e89af274b03064068c",
  "ocr_text": "GO DOWN WIT\nFERRY BOAT...",
  "confidence_score": 90.43,
  "ocr_tool": "tesseract",
  "tool_version": "5.5.2",
  "processed_at": "2026-02-23T20:54:40Z",
  "char_count": 917,
  "word_count": 137
}
```

### Verify surveilr captured the data

```bash
# Query the database
sqlite3 resource-surveillance.sqlite.db \
  "SELECT json_extract(content, '$.ocr_text') as ocr_text
   FROM uniform_resource
   WHERE uri LIKE '%ocr-tesseract%'
   LIMIT 1;"
```

## Supported File Types

- **Images**: JPG, JPEG, PNG, TIFF, TIF
- **PDFs**: Scanned PDFs (will extract text from images in the PDF)

## Troubleshooting

**Issue: "tesseract: command not found"**
- Solution: Install Tesseract binary (see Installation section)

**Issue: Poor OCR quality**
- Solution: Increase image resolution (300+ DPI recommended)
- Try preprocessing the image (grayscale, contrast adjustment)

**Issue: No data in database**
- Check that `OCR_FILE_PATH` is set correctly
- Verify the script has execute permissions: `chmod +x ocr-tesseract.surveilr[json].sh`
- Run the script directly first to see any error messages

## Advanced: Language Selection

To OCR text in other languages, install language packs:

```bash
# Install French language pack
sudo apt-get install tesseract-ocr-fra

# Install Spanish language pack
sudo apt-get install tesseract-ocr-spa
```

Then modify the script to use the language code in the tesseract command.

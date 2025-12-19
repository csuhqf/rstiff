# Publishing Guide

## 1. Open Source (Recommended)
Yes, it is highly recommended to push to GitHub first.
1. Create a **New Repository** on GitHub named `rstiff`.
2. Push your local code:
   ```bash
   git add .
   git commit -m "Initial commit for rstiff library"
   git branch -M main
   # Replace with your actual URL
   git remote add origin https://github.com/csuhqf/rstiff.git
   git push -u origin main
   ```

## 2. Prerequisites
- **Account**: You need an account on [crates.io](https://crates.io).
- **Token**: Get your API token from `crates.io/me` and run:
  ```bash
  cargo login <your-token>
  ```

## 2. Check Configuration (`Cargo.toml`)
I have pre-filled `Cargo.toml` with necessary metadata, but you **MUST check output**:
- **name**: I set it to `rstiff`. Check availability.
- **repository**: Replace `https://github.com/your_username/rstiff` with your actual repo URL.
- **license**: Defaulted to `MIT`. Change if needed.

## 3. Verify Dependencies
Crates.io does not allow git dependencies. I have switched `gdal` to `version = "0.18"`.
- Run `cargo build` to ensure the published version of GDAL works with your code.

## 4. Dry Run
Check for any packaging errors before uploading:
```bash
cargo publish --dry-run
```

## 5. Publish
When ready:
```bash
cargo publish
```

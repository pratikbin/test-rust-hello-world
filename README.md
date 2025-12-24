# Rust Hello World API & Web

A simple, high-performance web application written in Rust using [Axum](https://github.com/tokio-rs/axum).

It provides:
- A Web page at `/`
- A JSON API at `/api/hello`

## Local Development

1. **Run the server:**
   ```bash
   cargo run
   ```

2. **Open your browser:**
   - Web: http://localhost:3000
   - API: http://localhost:3000/api/hello

## Deployment (Vercel-like Platforms)

This project includes a `Dockerfile` suitable for deployment on platforms like **Railway**, **Fly.io**, **Render**, or **DigitalOcean App Platform**.

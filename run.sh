#!/bin/sh

# sudo apt install -y build-essential\
#                     pkg-config \
#                     npm \
#                     libglib2.0-dev \
#                     libgtk-3-dev \
#                     libsoup-3.0-dev \
#                     libwebkit2gtk-4.1-dev \
#                     libasound2-dev

npm install
npm run tauri dev
# npm run tauri build

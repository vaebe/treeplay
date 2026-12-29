#!/bin/bash
set -euo pipefail
# $1 为官方 VLC.app/Contents/MacOS，$2 为播放器可执行文件所在目录。
src="$1"
dest="$2"
mkdir -p "$dest/lib" "$dest/plugins"
for lib in libvlc libvlccore; do
  cp -L "$src/lib/$lib.dylib" "$dest/lib/$lib.dylib"
done
# 只打包本地文件播放相关模块，省去网络、投屏和 VLC 界面插件。
for name in filesystem cache_read cache_block prefetch mp4 mkv avi asf ts ps ogg flac wav \
    "packetizer_*" vout_macosx videotoolbox glconv_cvpx cvpx avcodec dav1d vpx aom opus faad vorbis mpg123 mad araw \
    auhal audio_format integer_mixer float_mixer samplerate speex_resampler ugly_resampler \
    simple_channel_mixer trivial_channel_mixer scaletempo gain remap \
    vmem swscale i420_rgb i420_nv12 i422_i420 chain transform blend deinterlace \
    amem adjust marq logo equalizer subtitle freetype yuvp subsdec spudec subsdelay \
    console_logger logger memory_keystore dummy; do
  cp "$src/plugins/lib"${name}"_plugin.dylib" "$dest/plugins/"
done

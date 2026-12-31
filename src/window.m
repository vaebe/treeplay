#import <AppKit/AppKit.h>
#import <AVFoundation/AVFoundation.h>
#import <QuartzCore/QuartzCore.h>

void treeplay_drag_window(void) {
    NSEvent *event = NSApp.currentEvent;
    if (event.type == NSEventTypeLeftMouseDown) [event.window performWindowDragWithEvent:event];
}

// 字段顺序与 video::State 一致。
typedef struct {
    double time, duration;
    float aspect;
    bool playing, failed, pending, ended;
} PlaybackState;

@interface TreePlayVideo : NSObject
@property(nonatomic, strong) AVPlayer *player;
@property(nonatomic, strong) NSView *stage;
@property(nonatomic, strong) AVPlayerItemVideoOutput *probe;
@property(nonatomic, strong) id endObserver;
@property(nonatomic, strong) id errorObserver;
@property(nonatomic) float speed;
@property(nonatomic) BOOL paused, ended, failed, seeking;
@property(nonatomic) NSUInteger seekID;
@property(nonatomic) double target;
@end

@implementation TreePlayVideo
- (void)clear {
    NSNotificationCenter *center = NSNotificationCenter.defaultCenter;
    if (_endObserver) [center removeObserver:_endObserver];
    if (_errorObserver) [center removeObserver:_errorObserver];
    _endObserver = nil;
    _errorObserver = nil;
    _seekID++;
    _seeking = _failed = _ended = _paused = NO;
    [_player pause];
    [_player replaceCurrentItemWithPlayerItem:nil];
    _probe = nil;
}

- (void)observe:(AVPlayerItem *)item {
    __weak TreePlayVideo *weakSelf = self;
    NSNotificationCenter *center = NSNotificationCenter.defaultCenter;
    _endObserver = [center addObserverForName:AVPlayerItemDidPlayToEndTimeNotification
        object:item queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note) {
            TreePlayVideo *video = weakSelf;
            if (video.player.currentItem == note.object && !video.seeking) video.ended = YES;
        }];
    _errorObserver = [center addObserverForName:AVPlayerItemFailedToPlayToEndTimeNotification
        object:item queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note) {
            TreePlayVideo *video = weakSelf;
            if (video.player.currentItem == note.object) video.failed = YES;
        }];
}
@end

void *treeplay_create(NSView *ui) {
    if (!NSThread.isMainThread) return NULL;
    TreePlayVideo *v = [TreePlayVideo new];
    v.player = [AVPlayer new];
    v.player.volume = 0.7;
    if (ui) {
        // AVPlayerLayer 直接显示解码画面，拖动窗口和切换侧栏只调整同一图层。
        ui.window.backgroundColor = [NSColor colorWithSRGBRed:24./255. green:24./255. blue:24./255. alpha:1.];
        NSView *stage = [[NSView alloc] initWithFrame:ui.bounds];
        AVPlayerLayer *layer = [AVPlayerLayer playerLayerWithPlayer:v.player];
        layer.videoGravity = AVLayerVideoGravityResizeAspect;
        layer.backgroundColor = NSColor.blackColor.CGColor;
        stage.layer = layer;
        stage.wantsLayer = YES;
        [ui.superview addSubview:stage positioned:NSWindowBelow relativeTo:ui];
        v.stage = stage;
    }
    return (__bridge_retained void *)v;
}

void treeplay_destroy(void *handle) {
    TreePlayVideo *v = (__bridge_transfer TreePlayVideo *)handle;
    [v clear];
    [v.stage removeFromSuperview];
}

void treeplay_resize(TreePlayVideo *v, double width, double height, bool foreground) {
    NSView *stage = v.stage;
    NSView *parent = stage.superview;
    CGFloat y = parent.isFlipped ? NSHeight(parent.bounds) - height : 0;
    NSRect area = NSMakeRect(0, y, width, height);
    CGFloat z = foreground ? 1 : 0;
    if (NSEqualRects(area, stage.frame) && stage.layer.zPosition == z) return;
    [CATransaction begin];
    [CATransaction setDisableActions:YES];
    stage.frame = area;
    stage.layer.zPosition = z;
    [CATransaction commit];
}

void treeplay_load(TreePlayVideo *v, const unsigned char *path, size_t len, float speed) {
    [v clear];
    if (!len) return;
    NSString *name = [NSFileManager.defaultManager stringWithFileSystemRepresentation:(const char *)path length:len];
    if (!name) { v.failed = YES; return; }
    AVPlayerItem *item = [AVPlayerItem playerItemWithURL:[NSURL fileURLWithPath:name]];
    item.audioTimePitchAlgorithm = AVAudioTimePitchAlgorithmTimeDomain;
    if (!v.stage) {
        // 无窗口的打包检查需要取一帧验证解码。正常播放不做像素回读。
        v.probe = [[AVPlayerItemVideoOutput alloc] initWithPixelBufferAttributes:nil];
        [item addOutput:v.probe];
    }
    [v observe:item];
    [v.player replaceCurrentItemWithPlayerItem:item];
    v.speed = speed;
    v.player.rate = speed;
}

PlaybackState treeplay_state(TreePlayVideo *v) {
    AVPlayerItem *item = v.player.currentItem;
    PlaybackState s = {0};
    s.failed = v.failed || item.status == AVPlayerItemStatusFailed || v.player.status == AVPlayerStatusFailed;
    if (!item || s.failed) return s;
    // 部分容器只有可播放的音轨。避免显示黑屏却一直播放声音。
    if (item.status == AVPlayerItemStatusReadyToPlay && CGSizeEqualToSize(item.presentationSize, CGSizeZero)) {
        BOOL hasVideo = NO;
        for (AVPlayerItemTrack *track in item.tracks) {
            if (track.enabled && [track.assetTrack.mediaType isEqualToString:AVMediaTypeVideo]) {
                hasVideo = YES;
                break;
            }
        }
        if (!hasVideo) {
            [v.player pause];
            v.failed = YES;
            s.failed = true;
            return s;
        }
    }
    double duration = CMTimeGetSeconds(item.duration);
    double now = CMTimeGetSeconds(v.player.currentTime);
    CGSize size = item.presentationSize;
    s.duration = isfinite(duration) ? MAX(0., duration) : 0.;
    s.time = v.seeking ? v.target : (isfinite(now) ? MAX(0., now) : 0.);
    s.aspect = size.height > 0 ? size.width / size.height : 0;
    s.ended = v.ended;
    if (s.ended) s.time = s.duration;
    s.playing = !v.paused && !s.ended;
    s.pending = v.seeking || item.status == AVPlayerItemStatusUnknown;
    return s;
}

void treeplay_seek(TreePlayVideo *v, double seconds) {
    if (!v.player.currentItem || !isfinite(seconds)) return;
    double duration = CMTimeGetSeconds(v.player.currentItem.duration);
    if (!isfinite(duration) || duration <= 0) return;
    v.target = MIN(MAX(0., seconds), duration);
    v.ended = NO;
    // 让旧速率先停下，否则跳转完成时直接换速可能让 AVPlayer 的时钟停住。
    // paused 只记录用户的操作，最后一次定位完成后再按最新倍速恢复。
    [v.player pause];
    v.seeking = YES;
    NSUInteger token = ++v.seekID;
    __weak TreePlayVideo *weakVideo = v;
    [v.player seekToTime:CMTimeMakeWithSeconds(v.target, 60000)
        toleranceBefore:kCMTimeZero toleranceAfter:kCMTimeZero completionHandler:^(BOOL finished) {
            dispatch_async(dispatch_get_main_queue(), ^{
                TreePlayVideo *video = weakVideo;
                // 快速拖动或切换文件后，旧定位的回调不能恢复播放。
                if (!video || video.seekID != token) return;
                video.seeking = NO;
                if (finished && video.target >= duration) video.ended = YES;
                if (!video.paused && !video.ended) video.player.rate = video.speed;
            });
        }];
}

void treeplay_toggle(TreePlayVideo *v) {
    if (v.ended) {
        v.paused = NO;
        treeplay_seek(v, 0);
    } else {
        v.paused = !v.paused;
        if (!v.seeking) v.player.rate = v.paused ? 0 : v.speed;
    }
}

void treeplay_speed(TreePlayVideo *v, float speed) {
    v.speed = speed;
    if (!v.paused && !v.ended && !v.seeking) v.player.rate = speed;
}

void treeplay_volume(TreePlayVideo *v, float volume) {
    v.player.volume = volume;
}

bool treeplay_has_frame(TreePlayVideo *v) {
    if (v.stage) return [(AVPlayerLayer *)v.stage.layer isReadyForDisplay];
    CVPixelBufferRef pixel = [v.probe copyPixelBufferForItemTime:v.player.currentTime itemTimeForDisplay:NULL];
    if (!pixel) return false;
    CVPixelBufferRelease(pixel);
    return true;
}

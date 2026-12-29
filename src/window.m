#import <AppKit/AppKit.h>
#import <QuartzCore/QuartzCore.h>

void treeplay_drag_window(void) {
    NSEvent *event = NSApp.currentEvent;
    if (event.type == NSEventTypeLeftMouseDown) {
        [event.window performWindowDragWithEvent:event];
    }
}

// 拖边框时让 Core Animation 缩放正在播放的图层，松手后才改变 VLC 的绘制尺寸。
@interface TreePlayVideoView : NSView
@property(nonatomic) BOOL resizing;
@property(nonatomic) NSRect target;
@property(nonatomic) NSSize surfaceSize;
@end

@implementation TreePlayVideoView
- (void)beginResize:(NSNotification *)note {
    self.resizing = YES;
}
- (void)endResize:(NSNotification *)note {
    self.resizing = NO;
    [self applyTarget];
}
- (void)applyTarget {
    NSRect target = self.target;
    if (NSIsEmptyRect(target)) return;
    [CATransaction begin];
    [CATransaction setDisableActions:YES];
    // 解码表面按整扇窗口确定。切换侧栏只改变图层位置和缩放，VLC 不用重建输出。
    CALayer *layer = self.layer;
    if (!self.resizing && !NSEqualSizes(self.bounds.size, self.surfaceSize)) {
        layer.affineTransform = CGAffineTransformIdentity;
        [self setFrameSize:self.surfaceSize];
    }
    NSSize base = self.bounds.size;
    if (base.width > 0 && base.height > 0) {
        CGFloat dx = layer.anchorPoint.x * (NSWidth(target) - base.width);
        CGFloat dy = layer.anchorPoint.y * (NSHeight(target) - base.height);
        [self setFrameOrigin:NSMakePoint(target.origin.x + dx, target.origin.y + dy)];
        layer.affineTransform = CGAffineTransformMakeScale(NSWidth(target) / base.width,
                                                          NSHeight(target) / base.height);
    }
    [CATransaction commit];
}
@end

// 视频层放在 GPUI 下方，浮层和鼠标事件仍由 GPUI 处理。
NSView *treeplay_surface(NSView *ui) {
    // 侧栏出现前先用面板底色填充窗口，避免透明区域短暂露出桌面。
    ui.window.backgroundColor = [NSColor colorWithSRGBRed:24./255. green:24./255. blue:24./255. alpha:1.];
    NSView *stage = [[NSView alloc] initWithFrame:ui.bounds];
    stage.wantsLayer = YES;
    stage.layer.backgroundColor = NSColor.blackColor.CGColor;
    stage.layer.masksToBounds = YES;
    [ui.superview addSubview:stage positioned:NSWindowBelow relativeTo:ui];
    TreePlayVideoView *video = [[TreePlayVideoView alloc] initWithFrame:stage.bounds];
    video.wantsLayer = YES;
    [stage addSubview:video];
    [stage release];
    NSNotificationCenter *center = NSNotificationCenter.defaultCenter;
    [center addObserver:video selector:@selector(beginResize:) name:NSWindowWillStartLiveResizeNotification object:ui.window];
    [center addObserver:video selector:@selector(endResize:) name:NSWindowDidEndLiveResizeNotification object:ui.window];
    return video;
}

void treeplay_resize(TreePlayVideoView *video, double width, double height, double vw, double vh,
                     double sw, double sh, bool foreground) {
    NSView *stage = video.superview;
    NSView *parent = stage.superview;
    CGFloat y = parent.isFlipped ? NSHeight(parent.bounds) - height : 0;
    NSRect area = NSMakeRect(0, y, width, height);
    NSRect fit = NSMakeRect((width - vw) / 2, (height - vh) / 2, vw, vh);
    NSSize surface = NSMakeSize(sw, sh);
    // 控制栏隐藏时让视频盖住上一帧的侧栏。仅改变合成顺序，鼠标事件仍交给 GPUI。
    CGFloat z = foreground ? 1 : 0;
    if (stage.layer.zPosition != z) {
        [CATransaction begin];
        [CATransaction setDisableActions:YES];
        stage.layer.zPosition = z;
        [CATransaction commit];
    }
    if (NSEqualRects(area, stage.frame) && NSEqualRects(fit, video.target) &&
        NSEqualSizes(surface, video.surfaceSize)) return;
    if (!video.resizing && NSEqualSizes(surface, video.surfaceSize)) {
        [stage.window disableScreenUpdatesUntilFlush];
    }
    video.surfaceSize = surface;
    stage.frame = area;
    video.target = fit;
    [video applyTarget];
}

void treeplay_remove(TreePlayVideoView *video) {
    [NSNotificationCenter.defaultCenter removeObserver:video];
    [video.superview removeFromSuperview];
    [video release];
}

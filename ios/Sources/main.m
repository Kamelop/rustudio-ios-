#import <UIKit/UIKit.h>

// Exported by the Rust static library (src/ios.rs). winit creates and owns
// the UIKit window and runs the existing Rustudio editor event loop.
extern void rustudio_ios_main(void);

int main(int argc, char *argv[]) {
    @autoreleasepool {
        rustudio_ios_main();
    }
    return 0;
}

import AppKit
import WebKit

let width = Int(CommandLine.arguments[2])!
let height = Int(CommandLine.arguments[3])!

// The local page is a single button. Each DOM message carries its new counter.
final class Preview: NSObject, WKNavigationDelegate, WKScriptMessageHandler {
    let page: WKWebView

    override init() {
        let options = WKWebViewConfiguration()
        options.websiteDataStore = .nonPersistent()
        page = WKWebView(frame: NSRect(x: 0, y: 0, width: width / 2, height: height / 2), configuration: options)
        super.init()
        options.userContentController.add(self, name: "gallery")
        page.navigationDelegate = self
        page.loadHTMLString(CommandLine.arguments[1], baseURL: nil)
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        snapshot(0)
        FileHandle.standardInput.readabilityHandler = { input in
            let commands = input.availableData
            if commands.isEmpty { exit(0) }
            DispatchQueue.main.async {
                for _ in commands {
                    self.page.evaluateJavaScript("document.querySelector('button').click()")
                }
            }
        }
    }

    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) { exit(1) }

    func userContentController(_ controller: WKUserContentController, didReceive message: WKScriptMessage) {
        guard let count = message.body as? UInt32 else { exit(1) }
        snapshot(count)
    }

    func snapshot(_ count: UInt32) {
        let config = WKSnapshotConfiguration()
        config.snapshotWidth = NSNumber(value: CGFloat(width) / (NSScreen.main?.backingScaleFactor ?? 1))
        page.takeSnapshot(with: config) { image, _ in
            guard let cg = image?.cgImage(forProposedRect: nil, context: nil, hints: nil),
                  let ctx = CGContext(data: nil, width: width, height: height, bitsPerComponent: 8,
                                      bytesPerRow: width * 4, space: CGColorSpaceCreateDeviceRGB(),
                                      bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue),
                  let pixels = ctx.data else { exit(1) }
            ctx.draw(cg, in: CGRect(x: 0, y: 0, width: width, height: height))
            withUnsafeBytes(of: count.bigEndian) { FileHandle.standardOutput.write(Data($0)) }
            FileHandle.standardOutput.write(Data(bytes: pixels, count: ctx.bytesPerRow * height))
        }
    }
}

let app = NSApplication.shared
app.setActivationPolicy(.prohibited)
let preview = Preview()
app.run()

import Foundation

typealias Completion = @convention(c) (UInt64, UnsafePointer<CChar>?, UnsafePointer<CChar>?) -> Void
enum Failure: LocalizedError {
  case message(String)
  var errorDescription: String? {
    switch self {
    case .message(let value): return value
    }
  }
}

@_cdecl("maui_url_launcher_invoke")
func invoke(_ id: UInt64, _ input: UnsafePointer<CChar>, _ finish: @escaping Completion) {
  let data = Data(String(cString: input).utf8)
  let reply: (Any?, Error?) -> Void = { result, error in
    do {
      if let error = error { throw error }
      let encoded = try JSONSerialization.data(
        withJSONObject: result ?? NSNull(), options: [.fragmentsAllowed])
      String(decoding: encoded, as: UTF8.self).withCString { finish(id, $0, nil) }
    } catch {
      error.localizedDescription.withCString { finish(id, nil, $0) }
    }
  }
  do {
    guard let args = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
      throw Failure.message("Invalid plugin arguments")
    }
    try handle(args, reply)
  } catch { reply(nil, error) }
}
#if os(macOS)
  import AppKit
#elseif os(iOS)
  import UIKit
  import WebKit
  import SafariServices
  private weak var presented: UIViewController?
  private final class Page: UIViewController {
    let browser: WKWebView
    init(_ view: WKWebView) {
      browser = view
      super.init(nibName: nil, bundle: nil)
    }
    required init?(coder: NSCoder) { return nil }
    override func loadView() {
      self.view = browser
      navigationItem.rightBarButtonItem = UIBarButtonItem(
        barButtonSystemItem: .done, target: self, action: #selector(close))
    }
    @objc func close() { dismiss(animated: true) }
  }
#elseif os(watchOS)
  import WatchKit
#else
  import UIKit
#endif

private func handle(_ r: [String: Any], _ done: @escaping (Any?, Error?) -> Void) throws {
  let mode = r["mode"] as? String ?? "default"
  let op = r["op"] as? String
  let url = URL(string: r["url"] as? String ?? "")
  let external = mode == "external" || mode == "default"
  #if os(iOS)
    if op == "supports" {
      done(true, nil)
      return
    }
    if op == "canClose" {
      done(mode.hasPrefix("inApp"), nil)
      return
    }
    if op == "close" {
      guard let view = presented else {
        done(false, nil)
        return
      }
      view.dismiss(animated: true) { done(true, nil) }
      return
    }
    guard let url = url else { throw Failure.message("Invalid URL") }
    if op == "can" {
      done(UIApplication.shared.canOpenURL(url), nil)
      return
    }
    let page = ["https", "http"].contains(url.scheme?.lowercased() ?? "")
    if mode == "external" || mode == "externalNonBrowser" || !page {
      UIApplication.shared.open(url, options: [.universalLinksOnly: mode == "externalNonBrowser"]) {
        ok in done(ok, nil)
      }
      return
    }
    guard
      var root = UIApplication.shared.connectedScenes.compactMap({ $0 as? UIWindowScene }).flatMap({
        $0.windows
      }).first(where: { $0.isKeyWindow })?.rootViewController
    else { throw Failure.message("No visible app window") }
    while let sheet = root.presentedViewController { root = sheet }
    let pageView: UIViewController
    if mode == "inAppWebView" || r["javascript"] as? Bool == false
      || r["domStorage"] as? Bool == false || (r["headers"] as? [String: String])?.isEmpty == false
    {
      let conf = WKWebViewConfiguration()
      conf.defaultWebpagePreferences.allowsContentJavaScript = r["javascript"] as? Bool ?? true
      if r["domStorage"] as? Bool == false { conf.websiteDataStore = .nonPersistent() }
      let view = WKWebView(frame: .zero, configuration: conf)
      var req = URLRequest(url: url)
      req.allHTTPHeaderFields = r["headers"] as? [String: String]
      let page = Page(view)
      if r["showTitle"] as? Bool == true { page.title = url.host }
      pageView = UINavigationController(rootViewController: page)
      view.load(req)
    } else {
      pageView = SFSafariViewController(url: url)
    }
    presented = pageView
    root.present(pageView, animated: true) { done(true, nil) }
  #else
    if op == "supports" {
      done(external, nil)
      return
    }
    guard external, let url = url else {
      done(false, nil)
      return
    }
    #if os(macOS)
      done(
        op == "can"
          ? NSWorkspace.shared.urlForApplication(toOpen: url) != nil : NSWorkspace.shared.open(url),
        nil)
    #elseif os(watchOS)
      if op == "open" { WKExtension.shared().openSystemURL(url) }
      done(["tel", "sms", "mailto"].contains(url.scheme ?? ""), nil)
    #else
      if op == "can" {
        done(UIApplication.shared.canOpenURL(url), nil)
        return
      }
      UIApplication.shared.open(url) { ok in done(ok, nil) }
    #endif
  #endif
}

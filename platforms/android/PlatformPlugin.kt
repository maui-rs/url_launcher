package rs.maui.url_launcher

import android.app.Activity
import android.content.*
import android.os.Build
import org.json.*
import rs.maui.generated.MauiPluginHost

object PlatformPlugin {
    fun attach() {
        MauiPluginHost.register("url_launcher") { activity, _, args, finish ->
            invoke(activity, args.getJSONObject(0), finish)
        }
    }

    private var sheet: android.app.Dialog? = null

    fun detach() {
        sheet?.dismiss()
        sheet = null
    }

    private fun invoke(a: Activity, r: JSONObject, done: (Any?, String?) -> Unit) {
        val mode = r.getString("mode")
        val op = r.getString("op")
        val uri = android.net.Uri.parse(r.getString("url"))
        val intent = Intent(Intent.ACTION_VIEW, uri).addCategory(Intent.CATEGORY_BROWSABLE)
        val supported = mode != "externalNonBrowser" || Build.VERSION.SDK_INT >= 30
        when (op) {
            "can" -> return done(intent.resolveActivity(a.packageManager) != null, null)
            "supports" -> return done(supported, null)
            "canClose" -> return done(mode == "inAppWebView", null)
            "close" -> {
                val open = sheet != null
                detach()
                return done(open, null)
            }
        }
        check(supported)
        if (mode == "externalNonBrowser") intent.addFlags(Intent.FLAG_ACTIVITY_REQUIRE_NON_BROWSER)
        val headers = r.getJSONObject("headers")
        val map = headers.keys().asSequence().associateWith { headers.getString(it) }
        val web = uri.scheme in setOf("http", "https")
        val js = r.getBoolean("javascript")
        val storage = r.getBoolean("domStorage")
        if (web && (mode == "inAppWebView" || mode == "inAppBrowser" || mode == "default")) {
            val service = Intent("android.support.customtabs.action.CustomTabsService")
            val tab =
                a.packageManager
                    .queryIntentServices(service, 0)
                    .firstOrNull()
                    ?.serviceInfo
                    ?.packageName
            if (mode != "inAppWebView" && js && storage && tab != null && map.isEmpty()) {
                val tabs = Intent(intent).setPackage(tab)
                tabs.putExtra(
                    "android.support.customtabs.extra.TITLE_VISIBILITY",
                    if (r.getBoolean("showTitle")) 1 else 0,
                )
                tabs.putExtras(
                    android.os.Bundle().apply {
                        putBinder("android.support.customtabs.extra.SESSION", null)
                    }
                )
                try {
                    a.startActivity(tabs)
                    return done(true, null)
                } catch (_: ActivityNotFoundException) {}
            }
            detach()
            val dialog = android.app.Dialog(a, android.R.style.Theme_Material_Light_NoActionBar)
            val view = android.webkit.WebView(a)
            view.settings.apply {
                javaScriptEnabled = js
                domStorageEnabled = storage
                allowFileAccess = false
                allowContentAccess = false
            }
            view.webViewClient = android.webkit.WebViewClient()
            val pane =
                android.widget.LinearLayout(a).apply {
                    orientation = android.widget.LinearLayout.VERTICAL
                }
            val close =
                android.widget.Button(a).apply {
                    text = "×"
                    setOnClickListener { dialog.dismiss() }
                }
            if (r.getBoolean("showTitle"))
                view.webChromeClient =
                    object : android.webkit.WebChromeClient() {
                        override fun onReceivedTitle(view: android.webkit.WebView, title: String?) {
                            close.text = "×   " + title.orEmpty()
                        }
                    }
            pane.addView(close)
            pane.addView(view, android.widget.LinearLayout.LayoutParams(-1, 0, 1f))
            dialog.setContentView(pane)
            dialog.setOnDismissListener {
                if (sheet === dialog) sheet = null
                pane.removeView(view)
                view.destroy()
            }
            sheet = dialog
            dialog.show()
            view.loadUrl(uri.toString(), map)
        } else {
            try {
                a.startActivity(intent)
            } catch (_: ActivityNotFoundException) {
                return done(false, null)
            }
        }
        done(true, null)
    }
}

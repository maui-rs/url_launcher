import { common } from '@kit.AbilityKit'
import { UIContext } from '@kit.ArkUI'
import { bundleManager } from '@kit.AbilityKit'
import { webview } from '@kit.ArkWeb'
interface Open {
  op: string
  mode: string
  url: string
  showTitle: boolean
  javascript: boolean
  domStorage: boolean
  headers: Record<string,string>
}
@Component
struct Browser {
  @StorageLink('maui.launcher.url') url: string = ''
  @State title: string = ''
  controller: webview.WebviewController = new webview.WebviewController()
  build() {
    if (this.url.length > 0) {
      Column() {
        Row() {
          Text(this.title || this.url).maxLines(1).layoutWeight(1)
          Button('×').onClick(() => { this.url = '' })
        }.padding(12).width('100%')
        Web({src:'',controller:this.controller})
          .width('100%').layoutWeight(1).fileAccess(false)
          .javaScriptAccess(AppStorage.get<boolean>('maui.launcher.js') ?? true)
          .domStorageAccess(AppStorage.get<boolean>('maui.launcher.storage') ?? true)
          .onTitleReceive(e => { if (e && AppStorage.get<boolean>('maui.launcher.title')) this.title = e.title })
          .onControllerAttached(() => {
            this.controller.loadUrl(this.url, AppStorage.get<webview.WebHeader[]>('maui.launcher.headers') ?? [])
          })
      }.height('100%').width('100%').backgroundColor(Color.White)
    }
  }
}
@Builder
export function MauiPluginView() { Browser() }
export async function invoke(method: string, args: Object[], context: common.UIAbilityContext, ui: UIContext): Promise<Object | null> {
  const r = args[0] as Open
  const inApp = r.mode.startsWith('inApp')
  switch (r.op) {
    case 'supports': return true
    case 'canClose': return inApp
    case 'close': {
      const wasOpen = !!AppStorage.get<string>('maui.launcher.url')
      AppStorage.setOrCreate('maui.launcher.url','')
      return wasOpen
    }
    case 'can':
      if (/^(https?|mailto|store|tel|sms):/i.test(r.url)) return true
      try {return bundleManager.canOpenLink(r.url)} catch (_) {return false}
  }
  if (inApp) {
    const headers: webview.WebHeader[] = []
    Object.keys(r.headers).forEach((key: string) => {headers.push({headerKey:key,headerValue:r.headers[key]})})
    AppStorage.setOrCreate('maui.launcher.js',r.javascript)
    AppStorage.setOrCreate('maui.launcher.storage',r.domStorage)
    AppStorage.setOrCreate('maui.launcher.headers',headers)
    AppStorage.setOrCreate('maui.launcher.title',r.showTitle)
    AppStorage.setOrCreate('maui.launcher.url',r.url)
  } else if (/^https?:/i.test(r.url)) {
    await context.openLink(r.url,{appLinkingOnly:r.mode === 'externalNonBrowser'})
  } else {
    await context.startAbility({uri:r.url,action:'ohos.want.action.viewData'})
  }
  return true
}

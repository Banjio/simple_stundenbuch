package de.stundenbuch.desktop

import android.app.Activity
import android.content.Intent
import android.provider.OpenableColumns
import androidx.activity.result.ActivityResult
import androidx.lifecycle.DefaultLifecycleObserver
import androidx.lifecycle.LifecycleOwner
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin
import java.io.File
import kotlin.concurrent.thread

@TauriPlugin
class DocumentsPlugin(private val host: Activity) : Plugin(host) {
    @Command
    fun transfer(invoke: Invoke) {
        val args = invoke.getArgs()
        val open = args.isNull("name")
        val intent = Intent(if (open) Intent.ACTION_OPEN_DOCUMENT else Intent.ACTION_CREATE_DOCUMENT)
        intent.addCategory(Intent.CATEGORY_OPENABLE)
        intent.putExtra(Intent.EXTRA_LOCAL_ONLY, true)
        intent.type = "*/*"
        if (!open) {
            val name = args.getString("name")
            intent.putExtra(Intent.EXTRA_TITLE, name)
            intent.type = when (name.substringAfterLast('.')) {
                "csv" -> "text/csv"
                "xlsx" -> "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                else -> "application/octet-stream"
            }
        }
        try {
            startActivityForResult(invoke, intent, "selected")
        } catch (_: Exception) {
            invoke.reject("storage")
        }
    }

    @ActivityCallback
    private fun selected(invoke: Invoke, result: ActivityResult) {
        // The picker can return before the WebView has resumed processing IPC.
        (host as LifecycleOwner).lifecycle.addObserver(object : DefaultLifecycleObserver {
            override fun onResume(owner: LifecycleOwner) {
                owner.lifecycle.removeObserver(this)
                host.window.decorView.post { complete(invoke, result) }
            }
        })
    }

    private fun complete(invoke: Invoke, result: ActivityResult) {
        if (result.resultCode == Activity.RESULT_CANCELED) {
            invoke.resolve()
            return
        }
        val uri = result.data?.data
        if (uri == null || uri.scheme != "content" || result.resultCode != Activity.RESULT_OK) {
            invoke.reject("storage")
            return
        }
        thread {
            val resolver = host.contentResolver
            val args = invoke.getArgs()
            try {
                val file = File(args.getString("path")).canonicalFile
                require(file.parentFile?.parentFile == host.cacheDir.canonicalFile && file.name == "transfer")
                val label = resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
                    if (it.moveToFirst()) it.getString(0) else null
                } ?: uri.toString()
                if (args.isNull("name")) {
                    require(file.createNewFile())
                    checkNotNull(resolver.openInputStream(uri)).use { input ->
                        file.outputStream().use { output ->
                            val buf = ByteArray(65536)
                            var total = 0L
                            while (true) {
                                val n = input.read(buf)
                                if (n < 0) break
                                total += n
                                require(total <= 128L * 1024 * 1024)
                                output.write(buf, 0, n)
                            }
                        }
                    }
                } else {
                    file.inputStream().use { input ->
                        checkNotNull(resolver.openOutputStream(uri, "w")).use { output ->
                            input.copyTo(output)
                        }
                    }
                }
                invoke.resolveObject(label)
            } catch (_: Exception) {
                invoke.reject("storage")
            }
        }
    }
}

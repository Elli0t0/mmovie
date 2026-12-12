package io.github.elli0t0.mmovie

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import kotlin.concurrent.thread

@InvokeArg
class PlayArgs {
    var uri: String? = null
    var packageName: String? = null
    var resumeMs: Long? = null
}

@InvokeArg
class ListVideosArgs {
    var uri: String? = null
}

@TauriPlugin
class MmoviePlugin(private val activity: Activity) : Plugin(activity) {

    @Command
    fun pickFolder(invoke: Invoke) {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
            addFlags(
                Intent.FLAG_GRANT_READ_URI_PERMISSION or
                    Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION
            )
        }
        startActivityForResult(invoke, intent, "pickFolderResult")
    }

    @ActivityCallback
    fun pickFolderResult(invoke: Invoke, result: ActivityResult) {
        val uri = result.data?.data
        if (result.resultCode != Activity.RESULT_OK || uri == null) {
            invoke.reject("cancelled")
            return
        }
        try {
            activity.contentResolver.takePersistableUriPermission(
                uri, Intent.FLAG_GRANT_READ_URI_PERMISSION
            )
        } catch (e: SecurityException) {
            invoke.reject("permission denied: ${e.message}")
            return
        }
        val ret = JSObject()
        ret.put("uri", uri.toString())
        invoke.resolve(ret)
    }

    @Command
    fun play(invoke: Invoke) {
        val args = invoke.parseArgs(PlayArgs::class.java)
        val uri = args.uri?.let { Uri.parse(it) }
        if (uri == null) { invoke.reject("uri required"); return }
        val intent = Intent(Intent.ACTION_VIEW).apply {
            setDataAndType(uri, "video/*")
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            if (!args.packageName.isNullOrEmpty()) setPackage(args.packageName)
            val resume = args.resumeMs ?: 0L
            if (resume > 0) {
                putExtra("position", resume.toInt())
                putExtra("resume_position", resume)
            }
        }
        try {
            startActivityForResult(invoke, intent, "playResult")
        } catch (e: Exception) {
            invoke.reject(e.message ?: "no player found")
        }
    }

    @ActivityCallback
    fun playResult(invoke: Invoke, result: ActivityResult) {
        val ret = JSObject()
        ret.put("resultCode", result.resultCode)
        invoke.resolve(ret)
    }

    @Command
    fun listVideos(invoke: Invoke) {
        val treeUri = invoke.parseArgs(ListVideosArgs::class.java).uri?.let { Uri.parse(it) }
        if (treeUri == null) {
            invoke.reject("uri required")
            return
        }
        thread {
            try {
                val out = JSArray()
                val rootDocId = DocumentsContract.getTreeDocumentId(treeUri)
                walk(treeUri, rootDocId, "", out)
                val ret = JSObject()
                ret.put("files", out)
                invoke.resolve(ret)
            } catch (e: Exception) {
                invoke.reject(e.message ?: "list failed")
            }
        }
    }

    private fun walk(treeUri: Uri, docId: String, prefix: String, out: JSArray) {
        val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(treeUri, docId)
        val projection = arrayOf(
            DocumentsContract.Document.COLUMN_DOCUMENT_ID,
            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
            DocumentsContract.Document.COLUMN_SIZE,
            DocumentsContract.Document.COLUMN_LAST_MODIFIED
        )
        activity.contentResolver.query(childrenUri, projection, null, null, null)?.use { c ->
            while (c.moveToNext()) {
                val id = c.getString(0) ?: continue
                val name = c.getString(1) ?: continue
                val mime = c.getString(2) ?: ""
                val rel = if (prefix.isEmpty()) name else "$prefix/$name"
                if (mime == DocumentsContract.Document.MIME_TYPE_DIR) {
                    walk(treeUri, id, rel, out)
                } else {
                    val docUri = DocumentsContract.buildDocumentUriUsingTree(treeUri, id)
                    val f = JSObject()
                    f.put("location", docUri.toString())
                    f.put("relative_path", rel)
                    f.put("size", if (c.isNull(3)) 0L else c.getLong(3))
                    f.put("modified", if (c.isNull(4)) 0L else c.getLong(4) / 1000)
                    out.put(f)
                }
            }
        }
    }
}

package io.netless.app.engine

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL

data class ReleaseInfo(val tag: String, val url: String, val notes: String)

/**
 * Release lookup for the UPDATE tab. The endpoint is a project constant; a fork
 * changes it in one place. No update is installed silently: the user opens the
 * release page and confirms the install in the system installer.
 */
object UpdateChecker {
    const val RELEASES_API = "https://api.github.com/repos/netless/netless/releases/latest"
    const val APK_ASSET_SUFFIX = ".apk"

    suspend fun latest(): Result<ReleaseInfo> = withContext(Dispatchers.IO) {
        runCatching {
            val connection = (URL(RELEASES_API).openConnection() as HttpURLConnection).apply {
                requestMethod = "GET"
                setRequestProperty("Accept", "application/vnd.github+json")
                setRequestProperty("User-Agent", "netless-android")
                connectTimeout = 10_000
                readTimeout = 10_000
            }
            try {
                if (connection.responseCode !in 200..299) error("HTTP ${connection.responseCode}")
                val body = connection.inputStream.bufferedReader().use { it.readText() }
                val json = JSONObject(body)
                val assets = json.optJSONArray("assets")
                var url = json.optString("html_url")
                if (assets != null) {
                    for (index in 0 until assets.length()) {
                        val asset = assets.getJSONObject(index)
                        if (asset.optString("name").endsWith(APK_ASSET_SUFFIX)) {
                            url = asset.optString("browser_download_url")
                            break
                        }
                    }
                }
                ReleaseInfo(
                    tag = json.optString("tag_name"),
                    url = url,
                    notes = json.optString("body").take(2_000),
                )
            } finally {
                connection.disconnect()
            }
        }
    }
}

package org.plentysoftware.weather

import java.io.BufferedReader
import java.io.ByteArrayOutputStream
import java.io.IOException
import java.io.InputStreamReader
import java.io.OutputStream
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.Socket

/**
 * BOM's free radar images come from its public (anonymous) FTP server, ftp.bom.gov.au/anon/gen/radar, the way BOM
 * documents for anyone to use ("Bureau of Meteorology radar images user guide"). Android has no FTP of its own, so
 * this is a small one: passive mode, read-only, a hard time limit on everything, size limits on what comes back,
 * and only BOM's own file names are ever asked for.
 *
 * FTP isn't encrypted (BOM offers its radar images no other way). Nothing about you is sent: the login is BOM's
 * anonymous one, and the only thing asked for is which radar's pictures.
 */
class BomFtp private constructor(private val control: Socket) : AutoCloseable {
    private val reader = BufferedReader(InputStreamReader(control.getInputStream(), Charsets.ISO_8859_1))
    private val writer: OutputStream = control.getOutputStream()
    private val host: InetAddress = control.inetAddress

    class FtpError(val code: Int, message: String) : IOException(message)

    companion object {
        const val HOST = "ftp.bom.gov.au"
        const val RADAR_DIR = "/anon/gen/radar"
        const val LAYERS_DIR = "/anon/gen/radar_transparencies"
        private const val CONNECT_MS = 8_000
        private const val READ_MS = 15_000
        private const val MAX_FILE = 3 * 1024 * 1024
        private const val MAX_LIST = 2 * 1024 * 1024

        /** Names this ever asks for or accepts: BOM's radar and transparency files only. */
        private val SAFE_NAME = Regex("^[A-Za-z0-9._*-]{3,80}$")

        /** Opens a session (anonymous login, binary mode). Call away from the main thread; close when done. */
        fun open(): BomFtp {
            val s = Socket()
            try {
                s.connect(InetSocketAddress(HOST, 21), CONNECT_MS)
                s.soTimeout = READ_MS
                val ftp = BomFtp(s)
                ftp.expect(220)
                ftp.command("USER anonymous").let { if (it.first == 331) ftp.command("PASS plenty-weather@").expect(230) else it.expect(230) }
                ftp.command("TYPE I").expect(200)
                return ftp
            } catch (e: Exception) {
                runCatching { s.close() }
                throw e
            }
        }

        private fun Pair<Int, String>.expect(code: Int): Pair<Int, String> {
            if (first / 100 != code / 100) throw FtpError(first, "BOM's radar server said: $second")
            return this
        }
    }

    private fun readReply(): Pair<Int, String> {
        var line = reader.readLine() ?: throw IOException("BOM's radar server closed the connection")
        val code = line.take(3).toIntOrNull() ?: throw IOException("BOM's radar server sent something unexpected")
        val text = StringBuilder(line.drop(4))
        // a reply over several lines: "220-..." until "220 ..."
        if (line.length > 3 && line[3] == '-') {
            var guard = 0
            while (guard++ < 200) {
                line = reader.readLine() ?: break
                if (line.startsWith("$code ")) break
                text.append('\n').append(line)
            }
        }
        return code to text.toString()
    }

    private fun expect(code: Int) = readReply().expect(code)

    private fun command(c: String): Pair<Int, String> {
        writer.write("$c\r\n".toByteArray(Charsets.ISO_8859_1))
        writer.flush()
        return readReply()
    }

    fun cd(dir: String) {
        require(dir.matches(Regex("^/[a-z_/]+$")))
        command("CWD $dir").expect(250)
    }

    /** A data connection (passive): the server's port, always to the server we're already talking to. */
    private fun data(): Socket {
        val (code, text) = command("PASV")
        if (code != 227) throw FtpError(code, "BOM's radar server wouldn't open a data connection")
        val nums = Regex("""(\d+),(\d+),(\d+),(\d+),(\d+),(\d+)""").find(text)?.groupValues?.drop(1)?.map { it.toInt() }
            ?: throw IOException("BOM's radar server sent an odd answer")
        val port = nums[4] * 256 + nums[5]
        val s = Socket()
        s.connect(InetSocketAddress(host, port), CONNECT_MS)
        s.soTimeout = READ_MS
        return s
    }

    private fun transfer(cmd: String, max: Int): ByteArray {
        val d = data()
        d.use { sock ->
            val (code, text) = command(cmd)
            if (code / 100 != 1) throw FtpError(code, text)
            val out = ByteArrayOutputStream()
            sock.getInputStream().use { input ->
                val buf = ByteArray(16 * 1024)
                while (true) {
                    val n = input.read(buf)
                    if (n < 0) break
                    out.write(buf, 0, n)
                    if (out.size() > max) throw IOException("BOM's radar server sent far too much")
                }
            }
            expect(226)
            return out.toByteArray()
        }
    }

    /** File names in the current folder matching [pattern] (BOM's server understands * in a pattern). */
    fun list(pattern: String): List<String> {
        require(pattern.matches(SAFE_NAME))
        return try {
            transfer("NLST $pattern", MAX_LIST).toString(Charsets.ISO_8859_1).lines().map { it.trim().substringAfterLast('/') }.filter { it.matches(SAFE_NAME) }
        } catch (e: FtpError) {
            // 450/550: nothing matches (that radar has no pictures just now)
            if (e.code == 450 || e.code == 550) emptyList() else throw e
        }
    }

    fun get(name: String): ByteArray {
        require(name.matches(SAFE_NAME) && !name.contains('*'))
        return transfer("RETR $name", MAX_FILE)
    }

    override fun close() {
        runCatching { command("QUIT") }
        runCatching { control.close() }
    }
}

package com.kokofiles.app.data

import java.io.IOException

/**
 * The sentence a person can read when a request fails.
 *
 * A snackbar used to print `e.message`, which is whatever the last layer threw: the
 * server's own refusal ("That folder already exists"), but also "Failed to connect to
 * /127.0.0.1:8787" or "Expected start of the object '{', but had 'EOF'". One is the
 * answer; the others are the app talking to itself. Only a message the server wrote for
 * a person is passed through, everything else becomes a plain phrase, and the throwable
 * itself goes to the log where a bug report can find it.
 */
fun reason(e: Throwable): String = when (e) {
    is Api.ApiException -> e.message?.takeIf { it.isNotBlank() } ?: "the server refused"
    is IOException -> "no connection to the server"
    else -> "something went wrong"
}

package ch.threema.domain.taskmanager

import java.util.regex.Pattern

class CommandMatcher {
    companion object {
        private const val COMMAND_REGEX = "(?m)\\A/(\\w+)(\\s+(.*))?"
    }

    private val pattern = Pattern.compile(COMMAND_REGEX)

    public fun matchCommand(command: String): Pair<String, String> {
        val commandMatcher = pattern.matcher(command)
        var command: String = ""
        var arguments: String = ""
        if (commandMatcher.find()) {
            command = commandMatcher.group(1)?: ""
            arguments = (commandMatcher.group(2)?: "").trim()
        }
        return Pair(command, arguments)
    }
}

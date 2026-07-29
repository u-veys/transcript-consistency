package ch.threema.domain.taskmanager

enum class ECustomCloseType {
    NORMAL,
    SHUFFLED,
    RANDOM,
}

class CustomCloseType(val closeType: ECustomCloseType, val fakeTitle: String?)

import QtQuick 2.0
import calamares.slideshow 1.0

Presentation {
    id: presentation

    Timer {
        interval: 8000
        running: true
        repeat: true
        onTriggered: presentation.goToNextSlide()
    }

    Slide {
        Image {
            anchors.centerIn: parent
            source: "welcome.png"
            width: 800
            height: 450
            fillMode: Image.PreserveAspectFit
        }
    }
}

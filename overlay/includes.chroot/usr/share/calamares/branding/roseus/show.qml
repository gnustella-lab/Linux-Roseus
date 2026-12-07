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
            anchors.fill: parent
            source: "slides/slide-01.png"
            fillMode: Image.PreserveAspectFit
            asynchronous: false
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            anchors.bottomMargin: 18
            text: "Cinnamon com o tema Roseus: papel de parede, painel e ícones próprios."
            color: "#f7f0f2"
            font.family: "DejaVu Sans"
            font.pixelSize: 18
            style: Text.Outline
            styleColor: "#1a0f16"
        }
    }

    Slide {
        Image {
            anchors.fill: parent
            source: "slides/slide-02.png"
            fillMode: Image.PreserveAspectFit
            asynchronous: false
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            anchors.bottomMargin: 18
            text: "O menu do Cinnamon com os ícones Roseus e os aplicativos do dia a dia."
            color: "#f7f0f2"
            font.family: "DejaVu Sans"
            font.pixelSize: 18
            style: Text.Outline
            styleColor: "#1a0f16"
        }
    }

    Slide {
        Image {
            anchors.fill: parent
            source: "slides/slide-03.png"
            fillMode: Image.PreserveAspectFit
            asynchronous: false
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            anchors.bottomMargin: 18
            text: "Drivers, aplicativos, atalhos e informações da distro em um só lugar."
            color: "#f7f0f2"
            font.family: "DejaVu Sans"
            font.pixelSize: 18
            style: Text.Outline
            styleColor: "#1a0f16"
        }
    }

    Slide {
        Image {
            anchors.fill: parent
            source: "slides/slide-04.png"
            fillMode: Image.PreserveAspectFit
            asynchronous: false
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            anchors.bottomMargin: 18
            text: "O tema Roseus selecionado em Temas, com a paleta rosa em toda a interface."
            color: "#f7f0f2"
            font.family: "DejaVu Sans"
            font.pixelSize: 18
            style: Text.Outline
            styleColor: "#1a0f16"
        }
    }

    Slide {
        Image {
            anchors.fill: parent
            source: "slides/slide-05.png"
            fillMode: Image.PreserveAspectFit
            asynchronous: false
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            anchors.bottomMargin: 18
            text: "O Nemo na pasta pessoal, com as pastas e os ícones do tema Roseus."
            color: "#f7f0f2"
            font.family: "DejaVu Sans"
            font.pixelSize: 18
            style: Text.Outline
            styleColor: "#1a0f16"
        }
    }
}

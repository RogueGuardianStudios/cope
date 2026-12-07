---
name: repository
kind: workbook
subject: "The files any repository holds beside its code: documents, images, scripts, data files, and what the hosting service reads"
purpose: "Saying what kind those files are of, in any project"
applies_to_files: [**/*.md, **/*.rst, **/LICENSE, **/LICENSE.*, **/.gitignore, **/.gitattributes, **/*.sh, **/*.bat, **/*.cmd, **/*.ps1, **/*.yml, **/*.yaml, **/*.json, **/*.png, **/*.jpg, **/*.jpeg, **/*.gif, **/*.svg]
kinds: [.github/workflows/**=CI workflow, .github/**=Hosting settings, **/LICENSE=Licence, **/LICENSE.*=Licence, **/COPYING=Licence, **/*.md=Document, **/*.rst=Document, **/*.png=Image, **/*.jpg=Image, **/*.jpeg=Image, **/*.gif=Image, **/*.svg=Image, **/*.ico=Image, **/*.sh=Script, **/*.bat=Script, **/*.cmd=Script, **/*.ps1=Script, **/.gitignore=Repository settings, **/.gitattributes=Repository settings, **/.editorconfig=Repository settings, **/*.json=Data file, **/*.yml=Data file, **/*.yaml=Data file, **/*.css=Style sheet, **/*.html=Page]
version: 1.0.0
---

This WorkBook brings kinds and nothing else. It has no entries: it gives no guidance for writing any of these files. It is here so that a file that is not code is still of a kind, in any project.

console.log("System Status: Script linked successfully.");
console.log("System Status: Engine initialized. Fetching core data...");

fetch("http://127.0.0.1:8080/api/projects")
    .then(response => {
        if (!response.ok) {
            throw new Error(`HTTP error! status: ${response.status}`)
        };
        return response.json();
    })
    .then(projects => {
        console.log("Handshake successful. Data received:", projects);
        
        const container = document.getElementById("project-container");
        container.innerHTML = "";

        projects.forEach(project => {

            const techItem = project.tech_stack
            .map(tech => `<li>${tech}</li>`)
            .join("");

            const cardHTML = `
                <article class="project-card">
                    <h3>${project.title}</h3>
                    <p>${project.description}</p>
                    <ul class="tech-stack">${techItem}</ul>
                    <a href="${project.repo_link}" target="_blank">View Source -></a>
                </article>
            `;

            container.insertAdjacentHTML('beforeend', cardHTML);
        })
    })
    .catch(error => {
        console.error("Handshake execution failed:", error);
        document.getElementById("project-container").innerHTML = 
            `<p style="color: red;">Error loading system data. Check console.</p>`;
    });

    fetch("http://127.0.0.1:8080/api/skills")
    .then(response => {
        if (!response.ok) {
            throw new Error(`HTTP error! status: ${response.status}`)
        };
        return response.json();
    })
    .then(skills => {
        const container2 = document.getElementById("skill-container");
        container2.innerHTML = "";

        const skillItem = skills.map(elem => `<li>${elem}</li>`).join("");

        const skillCard = `
        <article class = "skill-card">
            <ul>${skillItem}</ul>
        </article>
        `;

        container2.insertAdjacentHTML('beforeend', skillCard)   
    });
        